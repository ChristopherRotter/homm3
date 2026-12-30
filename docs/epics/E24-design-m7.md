# E24 design notes, M7

Working detail of E24 M7 (the town screen, closed 2026-12-23; the sub-lane `map-client-sub2`): its code readings, formats
and layouts, as section 7 of E24's design notes. The conventions of
[`E24-design.md`](E24-design.md) hold (its addresses, the manager, each reading compared with
VCMI 1.7.5 and confirmed by captures); decisions live in the epic file
([`E24-map-client.md`](E24-map-client.md)), done tasks in full in
[`E24-log-m7.md`](E24-log-m7.md).

## 7. The town screen

### 7.1 The view and its pieces (M7 T1a1, 2026-12-04)

Path read: `town_screen_init` 0x5C63C0 → `town_dialog_create` 0x5C34D0 (its items, §7.5) →
`town_screen_load` 0x5C6870 (the background and the pieces) → `town_screen_piece_create`
0x5C2EA0; `town_screen_refresh` 0x5D5410 (the click map); `town_screen_proc` 0x5D3240's frame
step (`town_screen_frame_step` 0x5D33B1) and its right click; `town_screen_piece_draw` 0x5C2FF0
read whole; `town_screen_hover` 0x5C77A0 at its buildings; `town_building_description` 0x5D2A40
read whole. The town lane read the tables and the pieces' construction at E09 T52 (survey
`E09-trades.md` §5) and the hall's companions at E09 T5b1 (`E09-towns.md` §16). Not read here:
the panel's drawing (T1a2), the network branches, the build's appearance on the screen
(`town_screen_show_build` 0x5D6A80: T4).

- **The view** is the screen's top 800 × 374: the faction's background `<prefix>Back.pcx`
  (`town_background_prefixes` 0x643040: TBCs, TBRm, TBTw, TBIn, TBNc, TBDn, TBSt, TBFr, TBEl) at
  (0, 0), then the pieces. The panel (§7.5) is the picture `townscrn.pcx` at (0, 374) and its
  items.
- **The pieces** (per faction, `clients/map/town/base.toml` and `ab.toml`, written from the
  tables): one per entry of `town_screen_draw_order` 0x642EB4 (44 bytes a faction, −1 none; 36 to
  42 entries), each a building id with its DEF (`town_building_defs` 0x643064), its place
  (`town_building_positions` 0x68A9BC: +2 x, +4 y; +0 is read by nothing) and its outline PCX
  (`town_building_outlines` 0x68A38C; its hit zone the same name with Z as its second letter,
  TO… → TZ…). Each piece is a DEF drawn with its group 0 at the place (`def_draw_plain`
  0x47BCF0, the DEF's full frame at (x, y)). Later pieces draw over earlier ones. Every DEF and
  every outline and zone the tables name exists in the archives (the AB ones for the Conflux).
- **Which pieces stand:** a piece shows when its building is in the town's standing set
  (+0x150): every building ever built less those an ever-built one supersedes, the engine's
  `Town::standing` (E09 survey §16.5). Beside the record's buildings:
  - **The display pieces** (`town_screen_pieces` 0x5C33F0, table 0x5C34A8): each opening of the
    screen builds the Castle's 23, the Stronghold's 27, the Fortress' 23 and the Conflux's 22, in
    no faction's record: they always stand.
  - **The halls' companions** (`hall_companions`, `town_build`'s switch 0x5BEC50): in the Rampart,
    the Necropolis and the Conflux a hall ever built brings its piece (10 → 23, 11 → 27, 12 → 28,
    13 → 29), never superseded; every town has the Village Hall, so 23 always stands there.
  - **The ship** (20; `town_ship_update` 0x5BF210, at each load of the screen): stands while the
    Shipyard stands and a boat or a hero is on the town's boat spot. The engine derives no
    building 20 (T-27, `h3_towns::service`) and the view tells neither the spot nor what is on it:
    **MCL-Q300**.
  - The pieces without an outline are exactly the display pieces and the companions: they have no
    hit zone, so no hover and no click.
- **A hidden piece** keeps its place in the order and its frame counter; its area item is
  disabled (`town_screen_load` 0x5C6B54).

### 7.2 The frames and the clock (M7 T1a1)

- **The step** (`town_screen_frame_step` 0x5D33B1, in `town_screen_proc` at every message):
  `town_screen_init` sets the deadline to now + 150 ms; once the clock passes it, it moves on by
  150 ms, or by the lateness when that is more (a late step is never repeated). Then the
  background is drawn, every piece in the drawing order with its frame stepped (the map's tick
  `adventure_tick` 0x4ED490 runs before each piece: the palettes' cycle, E24 design §1.6), and
  (0, 0, 800 × 374) is shown. VCMI 1.7.5 agrees on 150 ms (`BUILDING_FRAME_TIME`, "confirmed H3
  timing").
- **A piece's frames** (`town_screen_piece_draw` 0x5C2FF0; its counter starts at 0 when the screen
  loads its pieces and is kept through every refresh while the screen shows):
  - a DEF of more than two frames draws frame 0, then the counter's frame over it when the
    counter is not 0; the step advances the counter, back to 0 at the frame count (so the
    animation is frame 0 alone, then frame 0 under each of frames 1 to n − 1);
  - a DEF of one or two frames draws the counter's frame alone and never steps it;
  - **the Castle's Shipyard (6) and ship (20):** the counter is 1 once the Citadel (8) was ever
    built (+0x158), else 0: their DEFs' second frame shows the Citadel's moat (VCMI 1.7.5's
    comment agrees);
  - **the Dungeon's Mana Vortex (21):** with the Mage Guild 5 standing it draws frame 10, then the
    counter's frame over it unless it is 10, the counter stepping to 19 and back to 10; without
    the guild frame 0 and the counter's over it, 0 to 9. The counter starts at 0 in both cases,
    so with the guild the first nine steps draw frames 0 to 9 (the guildless vortex's) over frame
    10 before the loop settles on 10 to 19: **MCL-Q301** (VCMI 1.7.5 starts it at 10), answered
    (b): the client's profile starts it at 10 (§7.105).
- **The outline** of the hovered building (§7.3) is drawn right after its piece at each step, so
  pieces later in the order draw over it, and it appears or goes at the next step (up to 150 ms
  after the mouse's move): the hover draws nothing itself. Only while the option Town Outlines
  (`option_town_outlines` 0x698784, the system options' box, E27) is set.

### 7.3 The click map, the hover and the right click (M7 T1a1)

- **The click map** (`town_screen_refresh` 0x5D5410, at the screen's load and after each change:
  a hire, a build): the town dialog's 800 × 600 words (+0x50) cleared, then every standing piece in
  the drawing order writes building + 1 where its zone PCX's pixel is not 0; the last piece over a
  pixel owns it.
- **The hover** (`town_screen_hover` 0x5C77A0): over a piece's item the building is the click
  map's word at the point less 1 (`town_hovered_building` 0x6AA9E8; −1 where it is 0); the status
  bar (item 0x97, 7, 555, 734 × 19) shows at once TCOMMAND.TXT's generic word for it
  (`town_command_texts` 0x6A5D84): the guilds 0 to 4 record 14, the Tavern 16, the Shipyard and
  the ship 17, the Fort 28, the Citadel 29, the Castle 18, the halls 10 to 13 records 20, 22, 23,
  24, the Marketplace 26, the Silo 27, the Blacksmith 19; the special buildings 17, 21 to 23 and
  the Grail 26 their own name (BLDGSPEC, as `town_building_name` 0x4610E0); a dwelling 30 to 43
  and a horde 18, 19, 24, 25 record 21 with the plural of its creature (`town_creatures` by
  faction × 14 + building − 30; a horde's level from `horde1_hire_levels` and
  `horde2_hire_levels`); none elsewhere.
- **The right click on a building** (`town_screen_proc` 0x5D3F53): a box held while the button is
  (`message_box` style 4) with `town_building_description`'s text, titled, and one picture: the
  faction's hall icons (`town_hall_icon_defs` 0x67F578: HALLCSTL.def to HALLelem.def) at the
  building's frame, captioned with its name. A left click on a building that opens nothing shows
  the same in an OK box (style 1; the Silo, the special buildings without a window; the windows:
  T3 to T6).
- **The texts** (`bldgneut_load` 0x5B9450, `bldgspec_load` 0x5B94E0, `dwelling_text_load`
  0x5B9570; `town_building_name` 0x4610E0, `town_building_description` 0x5D2A40): a building below
  17 BLDGNEUT's row of its id (the Silo 15 BLDGSPEC's faction row 11 f + 10; the Blacksmith 16's
  description BLDGNEUT's row 19 + f); 17 to 26 BLDGSPEC's row 11 f + id − 17; a dwelling DWELLING's
  row 14 f + id − 30. The description is titled `{name}` and a blank line, but a dwelling's; the
  Rampart's Fountain (21) adds the Mystic Pond's text and both add the pond's week (GENRLTXT 678,
  or 679 with the amount and the resource: the view's `pond`). The records' numbers for the
  string catalogue are T2's.

### 7.4 VCMI 1.7.5 compared (M7 T1a1)

Its town screen (`client/windows/CCastleInterface.cpp`) and the factions' configs
(`config/factions/*.json`, `structures`), compared by script with the executable's tables:

- **Agrees:** every DEF and place but those below; the display pieces and the companions
  (`extraAnimation`, `extraTownHall` to `extraCapitol`); the Castle's Shipyard by the Citadel and
  the Mana Vortex by the guild; frame 0 under the current one (`CShowableAnim::BASE`); 150 ms.
- **Places** (VCMI's hand-set ones differ, the executable's are the original's; T1b's stills
  decide): the Castle's Mage Guild 2 (707 vs 706) and Village Hall (y 218 vs 209); the Rampart's
  Fort (79, 31 vs 63, 25); the Tower's Village Hall, 23, Grail and level 2 dwelling by 1 pixel; the
  Inferno's Silo, second horde, level 7 dwelling by 1 and level 4 upgrade (414, 203 vs 412,
  197); the Necropolis' 27 (y 251 vs 241) and level 4 dwelling by 1; the Stronghold's Mage Guild 2
  by 1; the Fortress' level 3 (y 88 vs 85) and level 4 dwellings by 1; the Conflux's halls by 1
  and level 7 upgrade (x 43 vs 34).
- **Outlines:** VCMI swaps the Rampart's Citadel and Castle outlines; the executable's pairs fit
  their DEFs better (the share of the outline's pixels on the frame's edge 0.63 and 0.61 against
  0.55 and 0.54). VCMI gives the Castle's level 6 dwelling `TOCSC101` with the zone `TZCSCAV1`;
  the executable `TOCsCav1` for both (0.68 against 0.63). The other names VCMI writes differently
  are byte-identical files (the Castle's and the Necropolis' docks and ships, the Inferno's Fort
  and Citadel).
- **The drawing order:** VCMI sorts by its own `z`, which inverts hundreds of the executable's
  pairs per faction; the original's is the table's.
- **The hover:** VCMI shows the building's own name (the level's: "Mage Guild Level 2") and for a
  dwelling GENRLTXT 16 with the plural; the original TCOMMAND's generic words (§7.3). VCMI draws
  the outline at once and over every piece, and animates it after a build (the build: T4).

### 7.5 What T1b records for the view; the panel's items (T1a2's start)

- **For the view** (T1b, situations and sequences): each faction's town with every building of a
  standard set standing (the top of each chain) and with few (a start's, to see the companions at
  each hall); the Castle with and without the Citadel and a Shipyard; the Dungeon with the Mage
  Guild 5 from the screen's opening on (MCL-Q301); a Shipyard with a boat on its spot and without
  (MCL-Q300); the animations over at least two seconds from the opening; the mouse over a building
  (the outline at the next step, under the later pieces; the status text), over a display piece
  and off every piece; Town Outlines off; a right click held on a building, on a Rampart's
  Fountain (the pond's line) and on a dwelling.
- **The panel's items** (`town_dialog_create` 0x5C34D0, read at its creations; their drawing is
  T1a2's, §7.6 to §7.9): the map entry lists each item's id, place, size and resource
  (`docs/exe/map.toml`).

### 7.6 The panel's contents (M7 T1a2, 2026-12-04)

Read whole: `town_screen_load` 0x5C6870, `town_panel_update` 0x5C66D0, `town_creature_panel`
0x5C5B40, the town list's `town_screen_list_update` 0x5C5AA0 and `town_screen_list_slot`
0x5C5970, `player_town_index` 0x4BAA10; `town_dialog_create`'s list top (0x5C3512 to 0x5C3568).

- **At each load** (the opening's and each switch's, §7.9): the name 0x95 the town's name (used as
  `c_sprintf`'s format: a `%` in a name would be read as a conversion); the status bar 0x97
  GENRLTXT 51 ("Town Screen"); the picture 0x96 `itpt.def` at `town_list_frame` 0x5BD700 with 0
  (2 f with a Fort ever built, 2 f + 18 without, one more when the town built today; M3's §4.5
  without its +2); the split button 0x9A disabled (state 0x1000); the panel `townscrn.pcx` 0x94
  in the viewing player's colours (subtype 0xD). For a new faction (the first load too) the last
  one's parts freed (`town_screen_free`), the resource bar's texts drawn, not shown
  (`resource_bar_redraw`: §4.7's, the shown player's), the background and the view's pieces
  (§7.1). Then at every load: the pieces' shown states, the town list, the music (§7.9), the bars
  (§7.7), the seven levels' creature DEFs (+0x40, the upgrade's when its dwelling was ever built;
  kept for the hire windows, not drawn here), `town_screen_refresh` (the click map, §7.3, and
  `town_panel_update`).
- **The icons and the income** (`town_panel_update`, at each refresh: the load, a hire, a build):
  `itmtl.def` 0x9E by the hall standing (+0x150, §7.1: a chain's top alone): the Village Hall 0,
  the Town Hall 1, the City Hall 2, the Capitol 3; `itmcl.def` 0x9F the Fort 0, the Citadel 1, the
  Castle 2, none 3; the income 0xA0 `%d` of `town_gold_income` 0x5BF600 (its low 16 bits, as the
  map's status window, MCL-Q16); then the creature panel.
- **The creature panel** (`town_creature_panel`): the eight cells' creatures (dialog +0x94) set to
  −1; the levels 0 to 6 in order, each only with its dwelling (30 + i) ever built (+0x158), each
  in the **next free cell** (a level without a dwelling leaves no gap): the creature
  (`town_creatures`, the faction's index i, or i + 7 with the upgraded dwelling 37 + i ever
  built); the cell's `cprsmall.def` at frame creature + 2; its text "+%d" (0x6817C0) with
  `town_dwelling_growth` (the week's growth with every bonus, `E09-growth.md` §1); both shown
  (state 4) with the same two texts: the hover GENRLTXT 589 ("%s growth per week") and the
  right-click text GENRLTXT 590 ("Weekly %s growth is %d", the total), each with the creature's
  singular. When the total exceeds the creature's base growth (+0x44) the right-click text goes on
  with GENRLTXT 591 ("\n\nBasic growth %d") and one line per bonus present, each taken off the
  rest: the castle's ("\n%s %+d" 0x68C1F0, the Castle's, the Citadel's or the Fort's name, the
  one standing); for an owned town the Statue of Legion's ("\n%s +%d" 0x68C1E8, artifact 133's
  name) and the level's Legion piece's (118 to 122 for levels 2 to 6); the horde's (its
  building's name); the external dwellings' (GENRLTXT 592, "\nExternal dwellings %+d", the town's
  count +0x118 at the creature's index); with the Grail (26) ever built what is left, under the
  Grail's name ("\n%s %+d"). The Portal of Summoning (a Dungeon with 22 standing) puts its
  creature (+0x3C; `portal_of_summoning_week` 0x5BD750 draws one when −1) into the next cell:
  text "+0" (0x6817BC), hover 589, right-click 590 with 0. The cells left are hidden with empty
  texts. Places: `town_creature_panel_cells` 0x6436E0 (22 + 55 c, 459) and (22 + 55 c, 507).
- **The eighth cell is mute:** the hover's switch (0x5C7CF9) and the right press's (0x5D4384)
  end at the seventh cell (ids 164 to 170, texts 172 to 178), so the eighth (171 and 179: only a
  Dungeon with all seven dwellings and the Portal's creature) shows no status text and no popup.
- **The town list** (`town_screen_list_update` at each load and scroll, `town_screen_list_slot`
  per slot): the screen player's towns (+0x40, count +0x3E) from the dialog's top (+0x4C, set once
  at the dialog's creation: the town's place in that list, `player_town_index`, less one, kept
  within 0 and count − 3); three slots `itpa.def` 0x9B + n: one at or past the count (the slot n,
  not top + n, is tested, as the map's §4.5) frame 0 and hidden; else shown at `town_list_frame`
  with 1 (§4.5's frames). The town's place (`town_screen_list_place` 0x6AAA50, −1 for a town not
  in the list) in view: the frame 0xA3 (`itpa.def` frame 1) shown and moved to y 430 + 32 n
  (subtype 0x35); the arrows 0x98 and 0x99 disabled (0x1000) at the top and at count − 3; the
  slots and the frame redrawn.

### 7.7 The two bars (M7 T1a2; the garrison bar M6's army dialog shares)

Read: `town_screen_bars` 0x5C6E10 again for its arguments, `garrison_bar_redraw` 0x5A9D80,
`garrison_bar_draw` 0x5A9DB0, `garrison_bar_hero` 0x5AA060, `garrison_bar_slot` 0x5AA230, whole
(H3API's `H3GarrisonInterface` Redraw, DrawHero, DrawCreature: the names confirmed).

- **Built** at each load and after each hero move (E09 T42b): the upper bar at (241, 387) with a
  garrison hero (+0xC): kind 0xA2, its picture the hero's portrait (+0x34), the town's owner, the
  hero's army (+0x91); without one: kind 0xA1, the town's owner as picture and owner, the army
  `town_garrison_army` 0x5C1460 gives. The lower bar at (241, 483): the visitor (+0x10) as the
  upper's hero, owned by its own owner (+0x22); without one: no picture (−1), no army, the
  viewing player as owner. A bar is 494 × 64 (`garrison_bar_redraw` shows that rectangle).
- **Fixed ids** (the town dialog's items, §7.5; a dialog that uses these functions has them): the
  upper bar's crest 0x64 (`crest58.def`) and portrait 0x7A, the lower's portrait 0x7C; the slots
  0x65 + i and 0x7E + i (`twcrport.def`, x 305 + 62 i); their counts 0x6C + i and 0x85 + i
  (`Verd10B.fnt`, y + 49); their selection frames 0x73 + i and 0x8C + i, the portraits' 0x7B and
  0x7D (`twcrport.def` frame 1).
- **The picture** (`garrison_bar_hero`): on the upper bar no picture (−1: a neutral town's
  garrison) hides the crest and the portrait; kind 0xA1 shows the crest at the owner's frame and
  hides the portrait; else the portrait takes the hero's large portrait (`hero_info`'s +0x34 PCX,
  subtype 0xB) and shows, the crest hidden. The lower bar shows its portrait or hides it. Each
  hides its portrait's frame.
- **A slot** (`garrison_bar_slot`): an empty one (no army, creature −1 or a count of 0 or less) its
  picture and count hidden; else the picture at frame creature + 2 and the count `%d`, both
  shown; its frame hidden either way.
- **The selection** (`garrison_bar_draw`, its arguments the draw flag and a creature): with −1 the
  bar's selected place (+0x2C) gets its frame (−1 the portrait's); with a creature (the Split
  button, 0x5D480E: the split mode +0x1C4 and both bars redrawn with the selected stack's creature)
  every empty slot and every other slot of that creature gets its frame, the selected none. With
  the flag every item of the dialog is drawn again.
- The bars' hover and clicks are E09 T62's (`town_hero_hover`, `town_garrison_hover`,
  `town_garrison_click`); the exchange is M6's.

### 7.8 The panel's hover, presses and keys (M7 T1a2)

Read: `town_screen_hover` 0x5C77A0 beyond §7.3 (its switches 0x5C7977 and 0x5C7CF9, the ids above
them), `town_screen_proc` 0x5D3240's press (0x200/12 or 14; the right button by the message's
+0xC bit 0x200), command (0x200/13) and key (2) branches for the panel's ids.

- **The hover** (the status bar 0x97, §7.3's way): 154 the split TCOMMAND 0 ("Split %s army", the
  selected stack's plural) with a stack selected, else 3 ("Split army"); 155 to 157 TCOMMAND 4
  ("View %s") with the slot's town's name; 158 the hall's icon TCOMMAND 20, 22, 23 or 24 by the
  hall standing; 159 the fort's 28, 29 or 18 by the Fort, the Citadel or the Castle, none without;
  160 GENRLTXT 256 ("Daily Income"); 164 to 170 and 172 to 178 the cell's hover (§7.6); the
  resource bar's 1001 to 1015 Help.txt's short text (`adventure_hints` 0x6A56E0's pair by
  `resource_bar_hint_pairs` 0x642E70 at id − 1001, or id − 1009 for the areas: wood, mercury,
  ore, sulfur, crystal, gems, gold, the date at 1008; the map's panel gives none there, §4.10);
  Exit TCOMMAND 8 ("Exit town"); the bars E09 T62's; every other item none (the picture, the
  name, the arrows, the frame, the eighth cell).
- **A press:** a town list's slot, left: that town (unless it is the shown one) becomes the
  shown one (its place into 0x6AAA50) and the screen reloads (§7.9); right: the town's quick view
  (`town_quick_view_create` 0x530120 at level 3, E09 T1b2a's; the current player's town at
  top + n) held at (520, 370) (`dialog_show_held` 0x530D30). The hall's icon, right: a held box
  (`message_box` 0x4F6570 style 4) with the hall's `town_building_description` 0x5D2A40 and its
  picture (type 22 + faction, the hall's id); the fort's, right: the same for the Fort, the
  Citadel or the Castle standing, nothing without; a cell or its text, right: a held box with the
  cell's right-click text and the creature (type 21) placed at the cell's right edge and top. The
  arrows, right: a held box with Help.txt's long text 306 or 307 (pairs 15, 16); the resource
  bar, right: held, left: an OK box (style 1), with the pair's long text. A left press on the
  icons, a cell, the picture, the name or the income does nothing; on the arrows the code would
  give the OK box too, if their button passes the press on (T1b looks).
- **A command** (a button's release): the up arrow 0x98 moves the list's top up one (above 0), the
  down 0x99 down one (below count − 3), the list updated and the screen refreshed (the shown town
  kept); the split 0x9A the split mode (§7.7); Exit 0x7800 (not from the right button) ends the
  screen (the message 0x4000/1), as do 0x200/10 and the turn's time running out (0x5D32C7: the
  window manager's result 0x7800).
- **Keys** (scan codes): Up (0x48) the previous town of the list (from place 1 on: the top one up
  when above 0), Down (0x50) the next (below count − 1: the top one down when below count − 3),
  each reloading the screen; Space (0x39) the two heroes swapped (`town_garrison_click` with 9)
  when both stand; Exit's hotkeys Enter (0x1C) and Escape (1, added to its keys at 0x5C563A).

### 7.9 The opening, a switch, the closing; the music and sounds (M7 T1a2)

Read: `town_screen_init` 0x5C63C0 whole, `town_screen_load`'s fade (0x5C6C74, 0x5C6DDA), the
switches in `town_screen_proc`, `town_screen_done` 0x5C71B0 and `town_screen_free` 0x5C70B0 (the
manager's vtable `town_manager_vtable` 0x643720: init, done, proc), `town_screen_open` 0x5BE210
(E09 T42b's).

- **The opening** (`town_screen_open` from the map's three entries): the input flushed, the busy
  cursor, the map's tick; the town dialog (§7.5); the frame clock's deadline now + 150 ms (§7.2);
  no building hovered; the town's place in the screen player's list (0x6AAA50); the pieces
  (§7.1); the resource bar (`resource_bar_create` 0x558BA0 on the dialog); the load (§7.6), the
  turn timer paused during it, between `window_manager_state` 0x602C50 (1, 4, 1), the map faded
  out with the mouse hidden (skipped when the manager's +0x48 says it is out already), and
  (0, 4, 0), the town screen faded in; the busy cursor off, the input flushed; then the heroes'
  visits (E09 T62) and a network game's branch (not read).
- **A switch** (a slot, Up, Down): the busy cursor, the new town's pieces, the load with the same
  fade (the dialog kept, the list's top as it stands), then the hover at item −1: the status bar
  empty, where the opening leaves "Town Screen" until the mouse moves.
- **The music:** at each load `play_music` 0x59ACB0 (name, 0, 1: the effect samples ended first)
  with the faction's track (`town_music_names` 0x6436BC: CstleTown, Rampart, TowerTown,
  InfernoTown, necroTown, dungeon, StrongHold, FortressTown, ElemTown); a switch to a town of the
  same faction asks for the playing track, which `play_music` drops (it goes on). The procedure
  serves the stream at every message (`music_service`).
- **Sounds:** none of the screen's own: the load, the procedure and the hover play no sample (the
  buildings' windows: T3 to T6).
- **The closing** (`town_screen_done`): the creature DEFs, the bars and the pieces freed
  (`town_screen_free`), the dialog removed and deleted, the resource bar deleted, the screen faded
  out (1, 4, 1); a network game's message (not read). Then `town_screen_open` selects the visitor
  when it is the shown player's (`hero_select`); the map's redraw, fade in and music are the
  map's (not read here).

### 7.10 VCMI 1.7.5 compared (the panel; M7 T1a2)

Its `CCastleInterface` (the constructor, `recreateIcons`, `keyPressed`), `CCreaInfo`,
`CTownInfo`, `CHeroGSlot`, `CTownList::CTownItem`, `CResDataBar` and
`CGTownInstance::getGrowthInfo`:

- **Agrees:** the places (the picture (15, 387), the icons (80, 413) and (122, 413), the bars
  (241, 387) and (241, 483) with slots 62 apart from 305, the town list's arrows (744, 414) and
  (744, 526), Split (744, 382), Exit (744, 544), the resource bar (3, 575), the income
  centred on (195, 443)); the icons' frames; the picture's frame (the Fort, built today); the
  panel in the viewer's colours; the crest in the owner's colour without a garrison hero; a
  cell's hover (589) and its popup's head (590) with the singular; Up and Down switch towns; the
  faction's track.
- **Differs** (VCMI's own, or for T1b to settle): the name at (83, 386), 140 × 20, editable by
  the owner, against (85, 387), 147 × 20; the status bar cut from the panel at (9, 555),
  732 × 18, against `TStatBar.pcx` at (7, 555), 734 × 19; one creature cell per level at fixed
  places (14 + 55 i, its picture 8 in), a gap for a level without a dwelling, against the
  original's packed cells and the mute eighth; VCMI's left clicks (a cell the recruit window,
  Ctrl or Alt a fast buy; the icons the hall and the recruitment; the income a market; the
  picture its wiki, its right click the faction's text), none in the original; the growth popup
  always lists the basic growth, a line each with no blank line, the hordes before the Statue,
  against the original's lines only with a bonus, after a blank line, the Grail's the remainder;
  the town list's hover the town's object name against "View %s", its popup at the item's centre
  against (520, 370); a switch opens a new window against the original's reload with its fade;
  the resource bar's popup the daily income against Help.txt's text (and an OK box on a left
  press); many more shortcuts (the fort, the market, the guild, the tavern, the exchange, the
  heroes' screens) beside the original's Enter, Escape, Up, Down and Space; no "Town Screen" at
  the opening.

### 7.11 What T1b records for the panel and the screen

- **Stills** (with the view's of §7.5): a town with few dwellings, levels skipped (the cells
  packed); every dwelling upgraded; a Dungeon with all seven dwellings and the Portal's creature
  (the eighth cell, its mute hover and right press); each hall level and fort level (the icons,
  the income, the picture with and without a Fort, and on the day of a build); a growth with
  each bonus (the castle, a Statue of Legion worn, a Legion piece, a horde, a flagged dwelling, the
  Grail) and with none; a garrison hero and a visitor, a neutral town's garrison (no crest), a
  garrison without a hero (the crest), an empty visitor bar; the town list with one, three and
  more than three towns, scrolled to each end; the status bar at the opening ("Town Screen") and
  after a switch (empty).
- **Sequences:** the hover over each panel item (the icons, the income, the cells and their texts,
  the list's slots and arrows, Split with and without a selected stack, Exit, the resource bar's
  amounts, areas and date); a right press held on each (the icons, a cell, a text, a slot, an
  arrow, the resource bar) and a left press on the resource bar (its OK box) and on an arrow (the
  OK box or the scroll); a stack selected then Split (the frames); a switch by a slot, by Up and
  by Down (the fades, the list's top); Space with both heroes; the opening's and the closing's
  fades, by Exit, Enter and Escape; the music at the opening and across a switch to another
  faction and to the same one.

### 7.12 The town screen's stills recorded (M7 T1b1, 2026-12-04)

Recorded under Wine (`h3map.py town`; the runbook's "The town screen's stills"): 27 stills of
`clients/map/town/set.toml`, each twice, the screens' digests and the live parts the same in both
runs (`kept/`). Their situations (`clients/map/town/situations/`) are the map's, a town's
buildings any of the map's built bits (`bits`, beside the set's: `h3_map_view::situation`'s
`TownSpec`).

- **The moment:** the clock frozen before the click that opens the town and stepped 10 ms at a
  time (the opening's fades wait on it, §7.9); the still is the screen's frame step at 1 050 ms
  after the click in every still, the pieces' counters 7 before it (seven steps since the load).
  The pointer parked over the panel's picture and moved there once the screen shows: no building
  hovered, the status bar empty (§7.8).
- **The set:** each faction with every building it can have (the map's bits 6 to 40 with the
  Capitol's and Castle's, by water: the Shipyard needs a boat's spot, E09 survey §5.3) and with a
  start's (the Village Hall, a Fort, the Tavern, the level 1 dwelling); the Castle's Shipyard
  without the Citadel; the ship (a boat on the spot); the cells packed with a building built today
  (`castle-skips`); the Town Hall with a Citadel and the City Hall without a Fort; both bars with
  heroes and armies (`castle-heroes`); the town list of three and of five; the Portal's creature
  in the eighth cell (`dungeon-portal`).
- **What they confirm** (memory and screen; T2 compares the pixels): the icons' frames (§7.6) in
  six combinations; the picture's 2 f, + 18 without a Fort, + 1 built today, and the list's the
  same + 2; the cells packed (`castle-skips`: Pikemen, Royal Griffins, Cavaliers in cells 0 to 2;
  the cell's frame the creature + 2); the eighth cell holding the Portal's creature with "+0";
  the crest at the owner's frame, hidden with a garrison hero; the bars' slots by position; the
  list's top at the dialog's creation (three towns, the second shown: top 0; five, the last: top
  2 = count − 3) with its frame and arrows (the down arrow's state disabled, bit 8, at the end);
  the two hides of §7.6 (a list slot past the count loses state bit 2, a cell bit 4); the Castle's
  Shipyard at counter 0 without the Citadel, 1 with it (§7.2); the ship standing with a boat on
  the spot (17, 22) and not without (MCL-Q300); **the Mana Vortex's counter 7 at the still with the
  fifth guild** (frames 0 to 9 over frame 10 for the first steps: MCL-Q301's slip, in the
  original's state).
- **Draws the stills avoid:** a new game's starting bonus (each situation chooses gold and
  writes the resources, a second hero of Red's selected for the parser); a standard set's level 2
  dwelling (30 in 100, E09 survey §5.3: the stills' buildings are chosen ones); a multi-creature
  dwelling's creature for the Portal (a Golem Factory's changed between runs: a Guardhouse
  flagged).
- **Not in the stills** (T1b2's sequences): the opening's "Town Screen" and fades, the steps'
  times, the hover and the outlines, the presses and their boxes, the switches, the closing, the
  music. A neutral town's garrison bar (no crest, §7.7) is not staged: no player's list opens a
  neutral town.

### 7.13 The town screen's sequences recorded (M7 T1b2a, 2026-12-04)

Recorded under Wine (`h3map.py town-frames`; the runbook's "The town screen's sequences"): ten
sequences of `clients/map/town/sequences.toml` on the stills' situations, each twice with the same
timeline (`clients/map/town/timelines/<id>.txt`, the live part at the opening's first frame step
beside it). Times are milliseconds after the click that opens the town, on the frozen clock; the
mouse poll's 33 ms grid runs from it. T1b2b records the switches, Space, the closing and the music.

- **The opening** (`dungeon-opening`; the others agree up to their first input): the click at 0
  runs `town_screen_init` at once (the pieces, their shown flags and the deadline 150 are in
  memory at 0), the busy cursor (`cradvntr.def` frame 1) until 250. The screen: the map at ½ (each
  channel shifted right by one) at 50 and ¼ at 100; the town dialog the topmost at 150, its screen
  shown at ¼, ½ at 200 and whole at 250. Its items' contents at 150 (T1b2b's harness; T1b2a
  read them at 151, a millisecond late: the lane's TRAPS) (the status bar
  GENRLTXT 51, "Town Screen", until the pointer first moves: a still's run moved it, §7.12), and
  the animated pieces' counters 1 there with no deadline moved (the screen's first draw steps
  them). The first frame step at 250 (the fades held the procedure; the deadline 150 passed by
  100, less than 150, so the next is 300), then every 150 ms: 300, 450, …, 1 050 (the stills'
  moment, the eighth step: their counters 7 before it), 1 200. The Mana Vortex with the fifth
  guild: its counter 1 at 150, then 2 to 17 at the steps to 2 400, through 0 to 9 first
  (MCL-Q301's slip in the original, as §7.12 saw at one step); a piece of eight frames goes back
  to 0 after 7.
- **The hover over the view** (`castle-hover`, `castle-hover-plain`): the status text at the
  pointer's millisecond (the hover runs on the move's message), the building in
  `town_hovered_building` then; the outline from the next frame step (that step's changed box
  takes in the outline's), gone at the step after the hover left; with Town Outlines off the steps'
  boxes are the plain ones and the texts the same. Over the Castle's cliff (the display piece 23,
  no zone) and over the sky: no building, the status bar emptied. The cursor stays
  `cradvntr.def` frame 0 everywhere on the screen.
- **A right press held on a building** (`rampart-right`): the Fountain's description box (the
  message box, vtable 0x63DB40, centred, with the Mystic Pond's lines) at the press's millisecond,
  the hovered building −1 from it; while it is held the frame steps stop (the screen's procedure
  does not run), and the release's millisecond takes one late step (the deadline moved by the
  lateness: 1 000 → 1 150); the cursor `crdeflt.def` frame 0 while the box shows. **A dwelling's right press is another popup:** vtable 0x640C7C,
  160 × 320 at (356, 16), the creature and its counts (`dwelling_popup_town` 0x551750, named at
  E09 T52 and not read: §7.3's "description box" holds for the other buildings; T2 reads it). After
  the release the hover runs again (the dwelling's text).
- **The panel's hover** (`castle-panel-hover`, `dungeon-portal-cells`, `inferno-fortless`): every
  item as §7.8 reads it, at the move's millisecond: the hall's and the fort's icons, the income,
  a cell and its text (the same text), the list's slot ("View %s"), Split ("Split army"), Exit, the
  resource bar's seven amounts and seven areas (the resource's name each) and the date, the bars'
  (E09 T62's); nothing over the name, the picture, an empty cell, a hidden slot, the arrows, the
  status bar; the fort's icon of a town without a Fort nothing; the eighth cell and its text mute
  (the seventh's text shown beside them).
- **The panel's held right presses** (`castle-panel-right`, `dungeon-portal-cells`,
  `list-five-left`): each box at the press's millisecond, gone at the release's, the frame steps
  stopped between. The hall's and the fort's icons: the description boxes (centred) with
  `hallcstl.def` at the building's frame (the Capitol 10, the Fort 7); a cell or its text: the
  growth box (GENRLTXT 590, with 591 and the bonuses' lines when there are any) and the creature's
  `twcrport.def`, **its left edge at the cell's right edge and centred on the screen's height**
  (y 300: (54, 204) for a box 192 high, (164, 140) for one 320 high; §7.8's "the cell's top" read
  otherwise); the list's slot: the quick view (vtable 0x6406F4, 194 × 186 at (520, 370)); an arrow,
  enabled or not: Help.txt's box; an amount, an area, the date: their boxes (centred); an empty
  cell, the eighth cell, the fort's icon without a Fort: nothing.
- **Left presses** (`list-five-left`): an amount: Help.txt's OK box (style 1, centred) at the
  **press**, its OK pressed by Enter's key down and the box gone at the key up; after it the
  amount's text item keeps state 7 (its press's bit; nothing redrawn) and the hover runs again. An
  arrow: no box (the button does not pass the press on: §7.8's open point); pressed (state 7) at
  the press, the list scrolled at the release (top 2 → 1 → 2: the slots' frames, the arrows'
  states, the shown town's frame hidden while its place is out of view).
- **A stack selected, then Split** (`castle-split`): the click selects the upper bar's first stack
  (its selection frame shown, Split enabled, the status text E09 T62's), Split's hover then
  "Split %s army" with the stack's plural; Split's click sets the split mode (1) and frames every
  empty slot of both bars (the selected one's frame hidden, the other creatures' slots without),
  as §7.7 reads it.
- **T1b2b** (below): the switches, Space, Exit, Enter and Escape, the music.

**T1b2b** (2026-12-04): eight sequences more, each twice with the same timeline (`list-three-slot`,
`list-three-keys`, `list-five-keys`, `list-pair-music` on the new still `list-pair`: Castle,
Castle, Rampart; `castle-space`; `castle-exit`, `castle-return`, `castle-escape`). The harness's
`every` dumps each millisecond's screen through the fades; `music` logs each `play_music` call
(xdd.c's 13.: what the game asks for, the captures' music volume being 0).

- **A switch** (a slot, Up, Down; times after the input that does it, T): the busy cursor
  (`cradvntr.def` frame 1) at once, the status bar "Town Screen" (GENRLTXT 51) again and the new
  place in `list` (a slot: the place at once, the list's top kept); the old town's screen at ½ at
  T+50, ¼ at T+100; at T+150 the new town's pieces, its music asked for, its screen at ¼, ½ at
  T+200, whole at T+250; its items at T+150 too (the status bar the hover's text under the
  pointer: a slot's "View %s", else empty); at T+250 the cursor back and the status bar emptied
  (the hover at −1, §7.9). The frame steps stop during the fades (the procedure held); at T+250
  the late step runs and the deadline moves on by max(150, the lateness) as §7.2 reads it
  (`list-three-slot`: deadline 450, the press at 400, the step at 650, the next 800;
  `list-three-keys`: deadline 600, the key up at 450, the step at 700, the next 750).
- **What takes it:** a slot's left **press** (the place at the press); Up and Down at the key's
  **release** (T is the key up; nothing at the key down). Up at the first town and Down at the
  last: nothing (no fade, no music). **Up moves the list's top up one whenever it is above 0**,
  the shown town's place in view or not (five towns, top 2, place 4: Up gives top 1, place 3;
  top 0, place 2; top 0, place 1), the arrows' states with it (the up arrow disabled at top 0).
- **The music:** at the opening at 150 (the load, after the map's fade out) and at a switch at
  T+150, `play_music(<faction's track>, 0, 1)` (looping, the effects stopped first): CstleTown,
  Rampart as §7.9 lists them. A switch to a town of the same faction asks for the same name again
  (`list-pair-music`: CstleTown at 550; `play_music` drops it, §7.9). **The closing asks for no
  music** (none in the 800 ms after it in `castle-exit`, `-return`, `-escape`, with and without a
  visitor selected): the town's track goes on over the map until the map asks for its own (not
  recorded here).
- **The closing:** Exit's click, Enter's or Escape's key down presses Exit (state 7, `30720 7 4`);
  the click's release or the key's **release** ends the screen (`top map` at that millisecond:
  the town manager's dialog gone, `town_screen_done`), then the screen changes every 50 ms from
  +50 to +250 (the town faded out, the map faded in: their digests left out, the map's palettes'
  phase being the load's real time), the cursor `cradvntr.def` frame 0 on the map. With a visitor
  (`castle-exit`) the map's hero is selected (its later frames the map's).
- **Space** (`castle-space`): at the key's release the bars swap (the upper bar's stacks into the
  lower's slots and back: the visitor in the garrison), in the step's box with no fade or reload.
  **A second Space did nothing** in both runs. The proc's test (0x5D4A7F) is the town's visitor
  +0x10 and garrison hero +0xC both set, and `town_swap_heroes` has no other condition, so after
  the first swap one of them reads −1 here; the situation writes its garrison hero into the
  town's record by hand (`castle-heroes`), so this may be the staging's. Open for T3, which plays
  the bars' heroes with the engine: a game's own garrison hero swapped twice, both fields read.
  **Answered** (T3b1, §7.22): a game's own garrison hero swaps back at the second press
  (`castle-swap`); the "nothing" was the staging's.

### 7.14 The town screen's view drawn (M7 T2a, 2026-12-05)

- **Ours:** `h3_map_view::town` (pure; *provisional*, M7's review list): the table
  (`clients/map/town/base.toml`, `ab.toml`), kept beside the map's asset tables and merged
  dependencies first; `View::load`, `town_screen_load`'s pieces (one per entry of the drawing
  order, shown while its building stands, the counter 0); `View::step`, the frame step (the
  background, then each shown piece's frames by `town_screen_piece_draw`'s rules of §7.2, every
  counter stepped). The background is a 24-bit PCX, drawn as it is (a dialog picture); each frame
  a DEF item's draw (group 0, the plain drawer with runs skipped: 0x47BCF0's). `step_index` gives
  the opening's draws on the recordings' clock: the load's at 150 the first (0), the steps at 250
  and from 300 every 150 ms (the stills' 1 050 the eighth, 7). `h3-map-view town <kept>` draws a
  kept still's view on a black screen.
- **Checked against the original's memory** in all 28 stills (a unit test over the kept parts,
  and the command at each draw): the pieces' order, places, shown flags and frame counts as the
  table and the town's standing set give them; their counters before and after the still's step
  as the model steps them from the load (the animations at 7 modulo their count, the Castle's
  Shipyard and ship at 1 with the Citadel ever built, the Mana Vortex with the fifth guild at 7
  over frame 10: MCL-Q301's slip).
- **Compared:** each still recaptured once for its view's digest (`view` in `kept/`: the 5-6-5
  screen with the rows from 374 set to 0; every whole digest as recorded), ours' view exact in
  all 28 (`h3map.py drawn`), ours' whole screens recorded (`town/kept/drawn.txt`). The palettes'
  cycle the map's tick runs before each piece (§7.2) shows in no still's view.
- **Left:** the panel (T2b); the screen over time, the outlines, fades and boxes (T2c); the
  standing set from the engine's view in play (the display pieces, the companions, the ship:
  MCL-Q300) T3's.

### 7.15 The town screen's panel drawn (M7 T2b, 2026-12-05)

- **Read at the items' constructions** (`town_dialog_create` 0x5C34D0, every constructor's pushes;
  `docs/exe/map.toml`'s entry): the texts' fonts, colours and alignments (the income `smalfont`
  colour 1 alignment 5, a cell's growth `smalfont` 4 and 1 at the cell + (0, 32), 32 × 20, a
  slot's count `Verd10B` 4 and 2 at the slot + (0, 49), 58 × 20, the status bar `TStatBar.pcx`
  under `smalfont` 1 and 1, the name `medfont` 1 and 0), the buttons' frames (the arrows and
  Split 0 and 1, Exit 4 and 5), the order (the drawing order: the view's area, the panel, the bars'
  crest, portraits and their frames, the list's slots and frame, the picture, the icons, the
  income, the cells with their texts, the bars' slots, counts and frames, the arrows, Split, Exit,
  the status bar, the name). The list's messages (`town_screen_list_slot`, `_update`): a slot at
  or past the count loses its state 2 alone (its frame 0 drawn: `ITPA.def`'s empty slot), the
  frame its state 4 (hidden) before each update; the arrows disabled (0x1000) at the top and at
  count − 3. A bar's count is `garrison_bar_draw`'s `%d` (0x5A9E26). The Portal's cell only with
  a creature (`dungeon-all`: the Portal standing, no creature, no cell).
- **Ours** (*provisional*, M7's review list): the layout `clients/map/layouts/town.toml` (its
  `[panel]` in `h3_ui::ui`'s format; `creature_frame` 2); `h3_map_view::garrison` (the bars'
  ids and rules, `garrison::show`: shared with M6's army dialog, which lays out its own places;
  the selection's frames T2c's); `h3_map_view::town::panel` (`panel`: `Facts` to the dialog, its
  list's frame moved to the shown town's slot, and the items' `Shown`; the keys `map.town.income`,
  `map.town.growth`, `map.town.portal`, `map.garrison.count`); `town::still` (a kept live part
  and its facts: the growths, the income, the Portal's creature, the other towns' pictures and
  the resource bar the kept items' numbers, the name and the build of the day its situation's,
  the hall, fort and picture by the map's tables' rules; `differences` against the kept items);
  `panels::resource_bar_of` (the adventure screen's bar for given amounts and date). The name is
  written as it is (MCL-Q302). `h3-map-view town <kept>` draws the whole screen: the view, the
  panel (its items checked: a difference fails), the resource bar, and the map's arrow cursor
  (`cradvntr.def` frame 0, as the opening leaves it: the sequences' timelines read type 1, frame
  0 from 250 ms on) at the still's pointer.
- **Compared:** the 28 stills captured again (all as recorded); ours' panel items as the
  original's in all 28 (a unit test and the command), ours' whole screen exact in all 28 (`drawn`,
  its view's mask gone: the one difference at the first draw was the cursor); `drawn.txt`
  recorded (each the original's digest).
- **Left:** the hover, the presses, the held boxes and a stack's selection (T2c); the facts from
  the engine's view in play (T3: the growths and the Portal's creature are no view's facts yet).

### 7.16 The town screen's sequences drawn, the opening and the hover (M7 T2c1, 2026-12-05)

T2c cut by the user at its start (M7 T2c1 the replay, the opening, the closing and the hover;
T2c2 the held boxes and the left presses; T2c3 a selection, Split, the switches and Space), each
by whole sequences of §7.13.

- **Read** (`town_screen_hover` 0x5C77A0 at its dispatch, its two switches and its end): the
  message's item; a piece's item (0 to 43) gives the click map's building less 1, kept as the
  hovered one, any other item −1; then the switch by building (§7.3) or by item, the text built
  in the dialog's +0x144 and sent to the status bar (0x97) at the end (0x5C7ED5), drawn and shown:
  a path that writes no text (a bar's slot without an army, `town_hero_hover` with no bar) leaves
  the last one. The hall's icon names the first of the Village, Town and City Halls standing,
  else the Capitol (0x5C7D1B); the fort's the first of the Fort, the Citadel, the Castle, else an
  empty text (0x5C7D9A); a cell and its text the item's own hover (`town_creature_panel`'s: an
  empty one for a hidden cell). The bars with no stack selected (+0x130 not −1): the upper
  bar's crest, portrait and its frame "Empty" without a garrison hero, else TCOMMAND 12 ("Select
  %s (in garrison)") with its name; the lower's portrait and frame "Empty" or TCOMMAND 32
  ("(visiting)"); a slot's frame (the bars' hidden frames take the mouse over their slots)
  `town_garrison_hover_other` 0x5C8080 with 0: nothing without an army, "Empty" on an empty slot,
  else TCOMMAND 12 or 32 with the creature's singular for a count of 1, else the plural (a
  creature past 150 the empty name). The resource bar's areas 1009 to 1015 are
  `resource_bar_create`'s (0x558D5A: 30 × 18 at each amount's left less 30), its hints
  `adventure_hints`' short texts (Help.txt 309 to 316). The frame step (0x5D33B1): the deadline
  moves by the lateness when it is more than 150, else by 150. The outline is the outline PCX
  through its own palette with index 0 transparent (`pcx8_draw_to_pcx16` 0x44FC70 with its last
  argument set) at the piece's place.
- **Seen in the recordings** (the original's frames captured again: `castle-hover`,
  `castle-panel-hover`, `castle-return`, `inferno-fortless`, all as recorded): the fade in's two
  screens (150, 200) are the town's at ¼ and ½ **with no cursor** (the mouse hidden through the
  fade), the status bar empty; the cursor's x is drawn even (the map's drawing, E17 design
  §9.9); the mouse poll (every 33 ms from the click) reads the mouse as it was **before** that
  millisecond's inputs (`castle-panel-hover` at 2 640: the move at 2 640 drawn at 2 673); an input
  at a deadline's millisecond is handled **before** the frame step it lets run: a move's hover
  then its step (1 200, 2 400), Enter's release closing the screen with the step undone
  (`castle-return` at 450). The hover over the view takes the click map wherever the view's area
  or a piece is under the mouse.
- **Ours** (*provisional*, M7's review list): `h3_map_view::town::hover` (the click map
  `ClickMap` from the zones `TZ…` of the shown pieces with an outline; `under`, the item that
  takes the mouse: the resource bar's original items over the panel's, the last in order whose
  area holds it, every item but the list's frame and its slots past the towns' count, the
  client's wide amounts 1016 to 1022 none; `hover`, `building_text`, `item_text`); `View::step_outlined`
  (the hovered building's outline after its piece's frames, with Town Outlines);
  `h3_map_view::town::sequence` (`Screen`: from the click, each millisecond the poll, the inputs,
  then the clock: the load's draw at 150, the fade's shifts 2 and 1, the busy cursor off and the
  first step at 250, the steps by the deadline; Exit's press by Enter or Escape and the screen's
  end at its release or at Exit's click; the numbers the timelines hold and `differences` from
  them; every other press, the keys Up, Down and Space and a right press with a box refused as
  `Unmodelled`); the keys `map.town.building`, `map.town.special` (BLDGSPEC 11 f + b − 17 by
  `<faction>-<building>`), `map.town.recruit`, `map.town.view`, `map.town.exit`,
  `map.town.daily-income`, `map.town.growth-hint`, `map.town.resource-hint`, and for Split and the
  bars the garrison bars' (`map.garrison.hint.split-army`, `.empty`, `.select-garrison`,
  `.select-visiting`: M6 T1c1's, merged meanwhile); the resource bar's seven areas in the
  adventure layout. `h3-map-view town-frames <id>` replays a sequence from its kept live part (a still's at
  250) and its situation (the town's name, Red's towns, the heroes' names: the map's or the
  type's), fails when the numbers differ from the timeline's (from the load on: `due`,
  `counters`, `shown`, `hovered`, `cursor`, `top`, Exit's item; at 0 the town's memory) and writes
  the whole screen (the view's last draw, the panel with the status bar's text and Exit's state,
  the resource bar, the fade or the cursor) wherever ours changed or the timeline holds a screen.
  A dwelling's or a horde's hover names no creature yet (**MCL-STUB-200**, T2c2's: the engine's
  ruleset). `sequences.toml`'s `drawn = false` marks the ten sequences T2c2 and T2c3 draw.
- **Compared:** the eight sequences of T2c1 (`dungeon-opening`, `castle-hover`,
  `castle-hover-plain`, `castle-panel-hover`, `inferno-fortless`, `castle-exit`, `castle-return`,
  `castle-escape`), their numbers as recorded and all 169 frames ours writes exact (`h3map.py
  drawn`: each frame's digest the recorded screen's in effect then), `timelines/drawn.txt`
  recorded.
- **Left:** the held boxes and the left presses (T2c2: the description boxes, the growth box,
  the quick view, `dwelling_popup_town`, the Help boxes, the OK box, the arrows' scroll, the
  dwellings' hover's creature); a selection, Split's mode, the switches, Space (T2c3).

### 7.17 The town screen's boxes of the arrows, the amounts and the cells drawn (M7 T2c2a, 2026-12-05)

T2c2 cut by the user at its start in two by whole sequences of §7.13: T2c2a `list-five-left` and
`dungeon-portal-cells`, T2c2b `castle-panel-right` and `rampart-right`.

- **Read:** a press on the panel (`town_screen_proc`, §7.8) shows `message_box` 0x4F6570, style 4
  (held, `popup_run_held`) with the right button's flag, else style 1 (an OK box): the resource
  bar's amounts, date and areas (0x5D4726) and the arrows (0x5D46D1) with the long text of their
  Help.txt pair (column 1: `resource_bar_hint_pairs` 0x642E70; the arrows' pairs 15 and 16),
  centred (x and y −1); a cell or its text (0x5D438B, 0x5D4652, the right button only) with the
  cell's right-click text and its creature (type 21 with the creature alone: `twcrport.def` at
  creature + 2, the plural as its caption, 0x4F5529), the corner asked the **cell's** item's right
  edge and top for both (the text's item is not read), none for the eighth cell (its ids are past
  the switch) or a hidden one. `message_box_layout` keeps a corner given on each axis unless it is
  −1 or the box reaches the screen's last column or row (x + width ≥ 799, y + height ≥ 599), else
  centres it on that axis (0x4F6072 to 0x4F60B8): the growth boxes keep x and centre y (§7.13's
  (54, 204), (164, 140)). The right-click text (`town_creature_panel` 0x5C5C45 to 0x5C6041):
  GENRLTXT 590 with the singular and the week's total (`town_dwelling_growth`); when it exceeds the
  creature's own (+0x44) by r: GENRLTXT 591 with the own, then, each taken off r: the castle's
  (`town_castle_growth` 0x5BF570, "\n%s %+d" 0x68C1F0, BLDGNEUT's Castle, Citadel or Fort by the
  first standing of the Castle, the Citadel); for an owned town (+0x1 not below 0) the Statue's
  (`town_statue_growth` 0x5BF810, "\n%s +%d" 0x68C1E8, artifact 133's name) and the Legion
  piece's (`town_legion_growth` 0x5BF900, artifacts 118 to 122 by the level from the second); the
  horde's (`town_horde_growth` 0x5BF770 named by `town_horde_building` 0x5BF6D0); the owner's
  dwellings' (+0x118 at the creature's index, GENRLTXT 592); and with the Grail ever built
  (+0x158 bit 26) what is left of r, under its name ("\n%s %+d").
- **Seen in the recordings** (both sequences captured again, timelines as recorded): from a held
  box's press to its release the screen has **no cursor** (the mouse manager's type 0 in memory,
  `cursor 0 0 …`), the cursor back at the release; an OK box shows `crdeflt.def`'s frame 0 at the
  press's point; a press's move runs the hover before the box (the status bar's text under the
  box at 1 300 in `dungeon-portal-cells`); a box or a button held stops the frame steps, the
  release's millisecond takes the late steps (§7.13); the eighth cell's hover **empties** the
  status bar (600: the switch's default, not "the text kept" as T2c1 had it); an arrow's left press
  shows no box (state 7), its release over it scrolls the list (the slots' frames, the shown
  town's frame hidden out of view, the arrows' states); the growth box's caption "Black Dragons"
  wraps in two lines.
- **Ours** (*provisional*, M7's review list): `town::sequence` (`Popup`: held or OK, its text, its
  creature, its asked corner, its OK pressed; `Screen`'s `pressed`, `popup`, `top`; the cursor's
  type in its line; `list` among the compared numbers); `town::growth` (`Growth` and `of`: the
  creature's growth and horde growth from the engine's core, the faction's horde of the level
  ever built and its `grail` building from its town record, the castle's share by the fort
  standing (the whole for the Castle, half for the Citadel, TWN-GRO-001's step 3), the week's
  total the kept cell's, the owner's dwellings the kept part's `dwellings`; the Statue's and the
  Legion's none until T3 takes the engine's `GrowthInputs`; `text` as read); `Still::growths`;
  `Still::panel` draws a town the list scrolls to and no still kept by its situation (its faction,
  a fort among its buildings, its build of the day); `MessageBox::place_at` (`h3-ui`);
  `town-frames` lays each box out with `h3_ui::message` (Red's colours, the original's profile)
  over the screen, the box's cursor over an OK box, none while held.
- **Compared:** `list-five-left` and `dungeon-portal-cells`, their numbers as recorded and all 42
  frames exact; the other eight sequences and the 28 stills unchanged; `timelines/drawn.txt`
  recorded.
- **Left:** T2c2b (the hall's and the fort's description boxes with `hallcstl.def`, the list
  slot's quick view 0x6406F4, the Fountain's box, `dwelling_popup_town` 0x551750, MCL-STUB-200);
  T2c3.

### 7.18 The town screen's description boxes, quick view and dwelling's popup drawn (M7 T2c2b, 2026-12-05)

T2c2b taken whole by the user at its start (offered in two by sequence): `castle-panel-right` and
`rampart-right`.

- **Read, a right press** (`town_screen_proc` 0x5D3240): the press's message sets
  `town_hovered_building` −1 (0x5D34B0) whatever the button, after the move's hover ran. Over the
  view the click map's building picks the case (the switches 0x5D34DA and 0x5D3EBD): the guilds,
  the Tavern, the Shipyard, the forts, the halls, the Marketplace, the Silo, the Blacksmith, 17,
  21, 22 and the Grail's 26 show the description box (0x5D3F53, the right flag; the left one an
  OK box, 0x5D3FAB); 23 only in the Tower, the Inferno, the Dungeon and the Stronghold (the switch
  0x5D3C65; nothing in the others); a dwelling (30 to 43, its index the building − 30) and a horde
  (18, 19 by `horde1_hire_levels` 0x68A364, 24, 25 by `horde2_hire_levels` 0x68A378, a pair a
  faction) `dwelling_popup_town`; the ship (20) and 27 to 29 nothing. The hall's icon (0x5D43EB)
  describes the first of the Village, Town and City Hall standing, else the Capitol; the fort's
  (0x5D44C9) the first of the Fort, the Citadel and the Castle, nothing without.
- **The description box:** `town_building_description` 0x5D2A40 with both flags (the title
  "{%s}\n\n", `building_title_format` 0x68C3B8, with `town_building_name` 0x4610E0; the Rampart's
  Fountain of Fortune adds `paragraph_break` 0x6603B0 and the Mystic Pond's description, and both
  add a break and the pond's week: GENRLTXT 678 for an amount of 0, else 679 with the amount and
  the resource's name), `message_box` style 4 at (−1, −1) with one picture of type 22 + faction
  (`message_box_picture` 0x4F4F12: `town_hall_icon_defs` 0x67F578, the frame the building, the
  caption its name; then the common tail as type 21's). The texts are copied, not formatted (the
  Citadel's holds "50%").
- **The quick view** (`town_quick_view_create` 0x530120 and `quick_view_army` 0x530990 read at
  their items): a dialog 194 × 186 with the flags 0x12 (a shadow), `townqvbk.pcx` in the owner's
  colours (a neutral town's the viewer's), at level 3 the status window's town's parts at its
  own places: `itpt.def` (12, 13), the name (75, 12), `itmtls.def` (76, 42), the garrison mark
  (158, 86), the silo's resources (15, 86) and (15, 98) or one at (15, 92), the income in
  `tiny.fnt` (153, 65), `itmcls.def` (114, 42), the army packed at `quick_view_army_places`
  0x6823B8 with each count 34 rows lower (32 × 13, id −1 at level 3). Held by `dialog_show_held`
  0x530D30 at (520, 370).
- **The dwelling's popup** (`dwelling_popup_town` 0x551750 and `dwelling_popup` 0x551780 read
  whole): the town's creature at the index (`town_creatures` 0x6747B4) and its available count
  (the town's +0x16); a dialog 160 × 320 at (356, 16) with a shadow, its vtable 0x640C7C (a base
  dialog's, inside the range E08 named `recruit_dialog_vtable`); its items the exe map's entry
  lists; the Conflux's elementals 112 to 115 take the neutral background while the game's
  +0x1F698 is 0 (not read further: no recorded situation shows it).
- **Seen in the recordings** (both captured again, timelines as recorded): the quick view and the
  dwelling's popup leave the cursor's type (the timelines' `cursor` reads type 1) and hide the
  mouse while held, as a held box does; their `top` is `other`; after a held popup's release no
  hover runs (`rampart-right`: the building stays −1 from the press to the end, the dwelling's
  text in the status bar from the press's move).
- **Ours** (*provisional*, M7's review list): `town::describe` (`press`, `name`, `text`; the keys
  `map.town.neutral-name`, `.neutral-text`, `.blacksmith-text`, `.silo-name`, `.silo-text`,
  `.special-text`, `.title`, `.paragraph`, `.pond-none`, `.pond`, the descriptions `raw`: a new
  `raw` on a key's original form in `h3-ui`'s catalogue); `town::quick` (`QuickView`, `shown` by
  the status window's `town_window`, `silo` from the engine's ruleset; the layout's
  `[quick_view]`); `town::dwelling` (`TownCreatures` from the engine's ruleset and the battle's
  asset tables, checked against `town_creatures` and the hire levels; `popup`'s items from the
  executable's literals, the layout's `[dwelling]` its assets; the keys `map.town.available`,
  `.available-word`, `.cost-label`, `.cost`); `town::sequence` (`Popup` with `Shows::Message`,
  `Quick`, `Dwelling`; the press's −1; no hover after a held popup); the hover's dwelling and horde
  text names its creature (MCL-STUB-200 lifted); `Still::quick_view`, the kept part's `recruits`
  and `pond` (`h3map.py`'s live part keeps them since T2c2b); `town-frames` draws the three
  popups. The quick view of a town no still keeps is refused (T3 takes the engine's view).
- **Compared:** both sequences' numbers as recorded and every frame exact (28 and 14); the other
  ten drawn sequences and the 28 stills unchanged; `timelines/drawn.txt` recorded.
- **Left:** T2c3 (a selection, Split, the switches, Space: six sequences).

### 7.19 The town screen's selection, Split, Space and switches drawn (M7 T2c3, 2026-12-05)

T2c3 taken whole by the user at its start (offered in two: the bars' two sequences, the four
switches): `castle-split`, `castle-space`, `list-three-slot`, `list-three-keys`, `list-five-keys`,
`list-pair-music`.

- **Read:** `town_screen_proc` 0x5D3240's head: the frame step (0x5D33B1,
  `town_screen_frame_step`) runs at every message the procedure gets, after the music's service
  and the turn timer's test, **before** the message's dispatch. So an input at a due millisecond
  steps first (`list-three-keys`' and `list-five-keys`' Up at 450 and 1050: `due 600` at the
  key's release, then the new town's pieces at 0); a held box, a held button and a switch's
  fades have their own loops. A closing message's step is not seen: the recording reads the
  manager's numbers only while it holds its dialog, gone at that millisecond (`castle-return`).
  The garrison logic with a town: `town_garrison_hover` 0x5C7400's last stack (E09 T21's) the
  lower bar's, or the upper's with a garrison hero, its only stack with the target in the other
  bar; `town_garrison_hover_other` 0x5C8080 with the flag 0 (TCOMMAND 12 above, 32 below).
- **Seen in the recordings** (all six captured again, every timeline as recorded): at a switch's
  input the status bar's item takes "Town Screen" (GENRLTXT 51) but **is not drawn again**: the
  screen keeps the press's hover text ("View Ashford") and the mouse is hidden from the input to
  the end (the busy cursor only in memory); Up and Down move the list's top first and draw the
  slots again with the **old** place (its frame hidden once out of view) and the arrows unchanged,
  the new place, the arrows and the panel at the load (+150, the hover's text under the mouse,
  then emptied at +250). Space (`castle-space`): the kept town after it has the visitor as its
  garrison hero and no visitor (the second Space then does nothing, §7.13's open point for T3).
- **The harness** (the common capture harness): a town sequence keeps a live part again at the
  first frame step after each change of the shown town or its heroes (`town_facts_key`: the
  town's index, its garrison hero and visitor, their armies) whose screen shows that town (a
  switch at a step's millisecond waits for the next step), as `timelines/<id>-live-<n>.toml`, n
  from 2: the facts ours takes there, as play takes the engine's view.
- **Ours** (*provisional*, M7's review list): the garrison logic's texts and modes moved from
  M6's army dialog into `h3_map_view::garrison` (`Hints::army`, `Hints::town`, `Mode`, `Named`,
  `slot_of`; the army dialog's behaviour unchanged, its tests as they were); `town::sequence`'s
  `Town` (a town's view, buildings, click map, place, facts, growths, pond, music) and
  `Opening::after` (each change's facts in order); the hover over a bar's slot by the shared
  logic (the split argument the split mode; every bar the screen player's: the owner tests not
  built), Split's text with the selected stack; a click in the mode Select selects (the hover
  again), the moves refused (T3's with the engine); Split's click its mode (`split 1`); Space at
  its release with both heroes: the next facts, the view kept, the selection ended; a switch (a
  slot's left press, Up and Down at their release: the bounds of §7.8): the next facts (refused
  unless their place is the target's), the new pieces at once, the old screen faded out from +50
  (`Screen::fading_out`, the screen as it was at the input), the load at +150 (the view drawn,
  the music asked for, the hover), the end at +250 (the cursor, the hover at −1, the late steps),
  inputs during it refused; `Screen::over` writes the screen's state over the panel (the status,
  the pressed buttons, the bars' frames and Split, a switch's arrows); the `music` lines with
  `Opening::music` (the town tables' `music`, `town_music_names` 0x6436BC), `split` and `music`
  compared; `town-frames` builds a `Town` from each kept live part (its spec by its place in Red's
  list) and draws the panel of the facts the screen took.
- **Compared:** the six sequences' numbers as recorded (the key switches after the harness's
  fix and the step-first order), every frame exact (16, 10, 16, 36, 41, 23); the other twelve
  sequences and the 28 stills unchanged; no `drawn = false` left; `timelines/drawn.txt` recorded.
- **Left:** T3 (the town screen in play).

### 7.20 The town screen in play (M7 T3a1, 2026-12-06)

T3 cut by the user at its start into T3a (the screen in play, read-only) and T3b (the bars'
moves, Space's second press).

- **Read:** a switch's three paths in `town_screen_proc` 0x5D3240 (a slot's press 0x5D4319, Up
  0x5D4996, Down 0x5D4A45): the manager's town (+0x38) set, `busy_cursor_start`,
  `town_screen_pieces`, `town_screen_load` with 1, the hover at −1, `busy_cursor_stop`; no
  `town_visit_buildings` (the Vortex, the Stables, the buildings visited once: only
  `town_screen_init`'s end, the opening's) and no direct learning, but `town_screen_load`'s
  `town_screen_bars` 0x5C6E10 teaches with a visitor and a guild ever built (0x5C7007). A switch
  learns and visits nothing: **MCL-Q304** (play sends no `Open` at a switch, (a) built).
- **The facts** (`h3_map_view::town::shown::TownShown`, owned: what the model's `Town` and the
  drawing read of a town; a kept still's by `Still::shown`, the engine's view's by
  `town::played::of`): the list the viewer's towns in the view's order (since T9 its list's: §7.92), each
  named by the map or the client's draw; the buildings the view's `built` by the faction's town
  record, the standing ones `h3_towns::Town::standing` (the engine's derivation), each by its
  original id; the cells the levels' creatures with a dwelling ever built (the upgrade's with its
  dwelling ever built), then the Portal's; the week's growths `h3_towns::growth` with the inputs
  the view lacks none (**MCL-Q303**); the growth boxes `town::growth::of`; the hall's and the
  fort's icons, the income, the pictures, the Pond, the available creatures, the garrison (the
  garrison hero's army, else the town's under the owner's crest), the visitor (the viewer's hero
  on the entrance), the heroes' names (the map's for their type, else the type's) and portraits
  (the type's; since T9 the hero's own, §7.92), each town's quick view. `h3-map-view` depends on `h3-towns` (pure,
  the purity allowlist).
- **The model** (`town::sequence`): `Screen::switch_place` (the place a switch by an input shows)
  and `Screen::give` (play gives that town's facts first, by place; the recordings' queue as it
  was), `Screen::tell` (a box over the screen), `Screen::now`; a refused input keeps its
  millisecond's clock (play goes on after it).
- **The drawing shared** (`h3_map_client::town_screen::Kit`): the town tables and layout, the
  catalogue, the archives' parts decoded as they are needed, the cursors; a town's view and click
  map from its facts; a screen composed over the facts of the town it shows (the fade out's last
  screen, the panel with the screen's state, the resource bar, a box, the fade in) and its cursor.
  `town-frames` draws through it (every frame as before).
- **The entries in play:** the timeline asks the host (`Hosted::towns`, `Loop::town_asked`,
  `TownOpened::Listed` for the selected town's slot, `TownOpened::Map` for a town of the viewer's
  clicked on the map while a town is selected) where it showed the notice; the window sends
  `TownCommand::Open` through the session (`Session::town`), builds the facts from the view after
  it and hosts the screen over the map (`h3_map_client::town_play::Hosted`, a `dialogs::Dialog`,
  `dialogs::host`: the map still under it). A hero's entry keeps the town screen's notice (not
  yet built: below).
- **Hosted** (*provisional*): the map's frame faded out (½ at 50 ms, ¼ at 100) under the busy
  cursor (`Dialog::busy`), the town's screen from the load (150) faded in to 250, the model's
  clock the host's milliseconds since the opening; the inputs before 250 and during a switch or
  the closing dropped (the original's load holds the procedure and flushes the input); the window's
  left press on an arrow, a slot or the resource bar the model's press, any other press taken at
  its release as a click (Exit, Split, a bar's slot); a press over an OK box its OK (Enter): since T9 each press
  and release as it comes, §7.90; the keys Up, Down, Space, Enter, Escape. The window has no right button (`h3_sdl::Event`): the held
  boxes are not reached in play. A left click on a building of the view: its window's notice over
  the screen (`Notice::TownWindow`, `map.stub.town-window`; MCL-STUB-7 narrowed); any other input
  the model refuses told in the report. A switch: the target's facts given by place (each town of
  the list built from the view at the opening, its view and click map at the switch: their DEFs
  decoded then, under the fade out). The music: each load's `music` line asked of play's player
  (`Dialog::music`, `Cue::Music`); the map's track asked again after the close (the map's own
  request at its return not read, *provisional*). The closing: the town faded out (½ at +50, ¼ at
  +100), the host's close at +150; the timeline told (`close_town`: the map drawn whole there,
  `Closing::select` choosing the visitor of the town shown last, `town_screen_open`'s
  `hero_select`), the map faded in (play's `fade_in`: ¼, ½, whole by +250).
- **Played** (`h3play.py run` on `list-three`'s map, `h3-map-view situation` gzipped): the
  selected town's slot opens Ashford, Down switches to Briarwood, Exit closes, the map back with
  Ashford selected; a town clicked on the map opens Briarwood, a building's click its notice
  (Enter closes it), Up switches to Ashford, Escape closes. One command each run (`town open 0`
  or `1`), every frame read back exact, every change the headless loop's.
- **Read for the boxes** (`town_visit_buildings` 0x5BD8E0's seven `message_box` calls, each
  only for a human here): style 1 (an OK box), centred (x, y −1); the Mana Vortex's GENRLTXT 580
  (0x5BD98D) and the Stables' 581 (0x5BDA2D) with no picture; the Wall of Knowledge's 582
  (0x5BDAE2) a picture of type 0x22 subtype 1, the Order of Fire's 583 (0x5BDB97) type 0x21
  subtype 1, the Academy of Battle Scholars' 584 (0x5BDC46) type 0x11 (experience) with the
  points, the Hall of Valhalla's 585 (0x5BDD03) and the Cage of Warlords' 586 (0x5BDDE4) not
  read yet (by the pattern the primary skills' 0x1F and 0x20); shown after the load's fade in
  (`town_screen_init`'s end, 0x5C65C5), the garrison hero's before the visitor's.
- **Left** (T3a2, the user's cut at T3a's partial end; built at T3a2, §7.21): a hero's entry into a town (its find's notice in
  `engine::visits`' `laid_live`, `Told::Notice(Notice::Town)`: the screen hosted at the walk's
  end with no `Open`, the visit's events' boxes); the boxes the opening's and the entry's events
  tell (the Vortex's GENRLTXT 580, the Stables' 581, the hero buildings' 582 to 586:
  `town_visit_buildings`' message boxes read, then recorded once each kind); play's frames
  compared with the original's recordings where the town and the inputs are the same (the
  opening, a switch, the closing).

### 7.21 A hero's entry, the visit's boxes, play against the recordings (M7 T3a2, 2026-12-06)

Taken whole by the user at its start (offered in two or three).

- **Read** (`town_visit_buildings` 0x5BD8E0, confirmed): the Hall of Valhalla's GENRLTXT 585
  (0x5BDD03) picture type 0x1F subtype 1, the Cage of Warlords' 586 (0x5BDDE4) 0x20 subtype 1;
  every call style 1, x and y −1. The Mana Vortex's box goes to the town's owner when human here
  (0x5BD95D), shown before the points are set; the Stables' (0x5BD9FD) and the buildings' to the
  hero's owner (+0x22). `docs/exe/map.toml` held both since E09 T62.
- **The boxes** (`h3_map_view::town::visit`: `Visited`, `boxes`, `stables`, `KEYS`): from the
  engine's events of the visit, the garrison hero's then the visitor's (`played::heroes`), each
  hero's Vortex (`SetSpellPoints`), Stables (`TimedMarkChanged` held of the engine's Stables
  object type: the wire's `object_type` is the rules' id, `visit::stables`, never the map's 94;
  told at the command's end, so the order is the branches', not the events'), building visited
  once (`GainPrimary`: Attack 585, Defense 586, Spell Power 583, Knowledge 582, pictures 31 to 34
  subtype 1; `GainExperience`: 584, picture 17 with the points). A hero's own boxes only (the
  events go to its owner: *provisional*, the original's "human here").
- **The model** (`Screen::visit`): the boxes queued; the first at the fade in's end (250), before
  the first frame step; Enter's release closes each and shows the next at once (no procedure
  between); after the last the cursor back, the hover again and the steps due at that millisecond
  (two: the deadline at 150 moved to the release, then due again). `Picture::Of(kind, subtype)`
  drawn by `finds::picture` (`pskill.def`'s frame and caption).
- **A hero's entry** (`Found::town`, `TownOpened::Entered`): live, a walk's visit of a town of the
  viewer's lays out the town screen's notice before its level-ups (`laid_live`); with a host that
  takes the town screen the timeline asks it at the walk's end (`Loop::entered`, no box), and the
  find's rest (its flag, marks, gain, level-ups, `found_end`) runs at the close
  (`Loop::found_done` from `dialog_gone`); a run again from the close given at the start does the
  same. The window sends no `Open`; the boxes come from the walk's events (`Session::last_events`,
  `HotSeat::last_events`: the frames told since the viewer's last `GameAccepted`). The town screen
  asked holds the map from the millisecond after its ask (`Loop::under_dialog`), as a run again's
  close does: the entry asks it inside its walk's end, whose idle step in that millisecond runs
  in both (play's `--check` found the window one map frame behind the headless loop).
- **Played** (`map/games/town-visit.window.txt` on `visit-play`): a hero's walk into Coldpeak, the
  town screen with its Wall of Knowledge box (no `Open`), Escape; Ashford's opening with its
  visitor's Stables box, Exit; 77 of 77 frames read back exact, 79 of 79 changes the headless
  loop's; T3a1's `town-list-three` still exact.
- **Level-ups** (`MCL-STUB-201`): the Academy's at a hero's entry open on the map after the close
  (the find's levels); an opening's take the engine's default at the close (`close_levels`). The
  original shows the level-up dialog over the town screen after 584.
- **Recorded** (`map/town/situations/<faction>-visit.toml`, six sequences `<faction>-visit`): a
  hero of Red's on the town's entrance from the map's start (it has not visited: a visitor that
  walked in during the staging took its boxes then) with its army in the map (`map_army`: both
  games read it); Castle's also a garrison hero written (two Stables boxes, the garrison hero's
  first). Every kind exact at once (580 to 586,
  584 with 1 000 points); `visit` in `sequences.toml` gives ours the boxes (play takes the
  events').
- **Play against the recordings** (`h3-map-view town-frames <id> --engine`,
  `h3map.played_town_sequences`): ours with play's facts (the situation begun by the engine,
  Red's `Open` played, `town_play::Facts::of` on Red's view) and play's boxes (the `Open`'s
  events), the recording's inputs, every frame against the recorded screen; the facts that differ
  from the kept live part named. Found and fixed: the screen's display pieces and the halls'
  companions (the town table's `display`, `companions`: the original's `town_screen_pieces` and
  `hall_companions`, no engine record holds them) missing from play's `standing` and
  `every_built` (the Castle's, Fortress's and Stronghold's display pieces, a Rampart's,
  Necropolis' and Conflux's companions); the list's top at the opening (`played::top`: the place
  less one within 0 and count − 3; play's was 0); the Pond's none (`[0, -1]`, play's `[0, 0]`).
  Then every sequence whose facts the engine's map can hold is exact with play's facts (the
  opening, the switches, the closing, the hovers, the boxes); those of `castle-heroes` cannot be
  (its garrison hero and walked visitor are the harness's writes).

### 7.22 The bars' moves recorded, modelled and played (M7 T3b1, 2026-12-06)

Taken whole by the user at its start (offered in two, three or whole), then cut at the map's side:
play's map model (`h3_map_view::timeline`) learns no hero leaving or arriving outside a walk or a
battle, so the heroes' moves in play wait for T3b2 (`MCL-STUB-203`, their notice).

- **Read** (confirmed in the executable): `town_garrison_click` 0x5D4C10 whole, its common end
  0x5D509F (nothing selected, the split mode off, both bars drawn again, Split disabled); a
  portrait's select (mode 0) replaces a stack's and disables Split (0x5D4CA2);
  `town_hero_hover` 0x5C7250's modes with a portrait selected: 4 the hero screen ("View %s",
  TCOMMAND 4), 7 the visitor in and 8 the garrison hero out ("Move %s", 6), 9 the swap
  ("Exchange %s with %s", 7); `town_hero_in_click` 0x5D5150 (GENRLTXT 276, the armies do not
  fit) and `town_hero_out_click` 0x5D5220 (19 with the heroes' count, 20 an empty army), each an
  OK box style 1 centred; `town_swap_heroes`; Space (0x5D4A7F) only with both heroes;
  `town_screen_proc` hovers again after a click with the click's message (0x5D420F): after a
  box, at its close. The creature dialog of a bar opens at (119, 20) with its Dismiss for a bar
  without a hero or an army of more than one stack (0x5D4D28); its morale with a town
  (`stack_base_morale`): the town's own garrison's from the town's buildings (TWN-SIE-003:
  `h3_towns::siege`'s morale), the Alliance's join.
- **The model** (`h3_map_view::town::sequence::bars`): `Screen::ask` names each move before it
  is played (`Ask`: a stack's `Move`, `Heroes(Enter | Leave | Swap)`, `Split`, `View` with its
  Dismiss, the hero screen, a window's command); the host answers with the facts after it (taken
  as a switch's, the view kept) or `refuse` (the refusal's box, the click's end at its close).
  The windows (`Window::Creature`, `Window::Split`) are the host's to lay out, draw and drive;
  the screen holds its procedure under them (no frame step), keeps the mouse's point, and takes
  the window's cursor (`crdeflt.def` frame 1 over an item) and its close (`window_closed`: the
  click's end, the hover again; the split's close leaves the status bar empty, *provisional*:
  recorded, not read). The creature dialog's idle tick (`h3_ui::stats::STEP_MS`) moves the
  frames' deadline (`frame_deadline` 0x698998, shared: set 100 ms on at the opening; recorded,
  `castle-dismiss`'s `600 due 700`).
- **The host** (`h3_map_client::town_play`): `Bars` turns an ask into the engine's command
  (`ArmyRef::Garrison` and the hero's army, TWN-ROW-001; `TownCommand::Heroes`), its refusals
  the original's boxes by the engine's error (`ArmiesDoNotFit` 276, `TooManyHeroes` 19,
  `EmptyArmy` 20); `Over` drives M6's creature and split dialogs over the screen (in the client:
  in the model they would run in both of coverage's builds); `Hosted` sends the command through
  the session and gives the facts from the view after it (`Chain`: each move's facts at a fixed
  address). The creature dialog over the town offers no upgrade yet (`MCL-STUB-202`).
- **Recorded** (`map/town/situations/castle-bars.toml`, `castle-crowded.toml`,
  `castle-pair.toml`; six sequences `castle-stacks`, `castle-enter`, `castle-refused`,
  `castle-swap`, `castle-split-bars`, `castle-dismiss`): the harness's `enter` (a hero's last walk
  step into the town's garrison, the game's own hero, no write), a sequence's `refused` (the
  refusal's box ours shows: play takes the engine's error). Space's second press swaps back
  (`castle-swap`): §7.13's open point answered (the earlier "nothing" was the harness's written
  garrison hero). All six exact with the kept facts; with play's (`--engine`) all but
  `castle-swap` (its garrison hero walked in during the staging: no engine map holds it).
  `castle-heroes`' and `castle-visit`'s sequences still cannot be played with play's facts (the
  harness's garrison heroes): `played_town_sequences` reports them failed, as on `master`.
- **Played** (`map/games/town-bars.window.txt` on `castle-bars`): the garrison's stack moved and
  merged, the creature dialog's Dismiss and its yes, a split onto an empty slot, each the
  engine's command and its view after it; the heroes' move's notice; 41 of 41 frames read back
  exact, 42 of 42 changes the headless loop's.

### 7.23 The map told of the town screen's moves (M7 T3b2a, 2026-12-06)

T3b2 cut by the user at its start (offered in two, the map's side first, or whole): T3b2a the
map's model told of the moves at the screen's close, T3b2b the moves played in play
(`TownCommand::Heroes`, `MCL-STUB-203` lifted, a played window game against the engine's view).

- **Read** (the map's side of each move and of the close): `town_visitor_to_garrison` 0x4B9FC0's
  rest (`army_absorb`: the garrison's army into the visitor's, all or nothing; the hero's place in
  the player's list found by its own loop, `hero_hide`, the list closed up and its last entry −1,
  the count less one; the player's selected hero +0x4 −1 when it was this one and, for the current
  player, the manager's +0x1EC and +0x20C 0: no longer lifted); `town_garrison_to_visitor` and
  `town_swap_heroes` (E09's: `hero_place` appends to the list and shows the hero on the entrance,
  the swap's old visitor leaves as the move into the garrison does); none of the three draws the
  map. The close: `manager_run` 0x4B0C70 ends with `adventure_full_update` 0x417420 with 1, 0
  (both lists updated, `status_window_choose` with 1, 0, 0: forced; the view, the minimap; the
  whole screen shown), `status_window_set_kind` (0, −1) and the fade in; then `town_screen_open`'s
  `hero_select` of the visitor when it is the shown player's (lifted, centred, the lists, the
  window). Every opening returns through it: the town list's selected slot and the selected town
  clicked (`hero_move_loop`'s two openings 0x4081F3 and 0x4082F0, from `adventure_click`
  0x4099A4 and `tile_click_path`: nothing after the screen), the hero's entry (`town_visit`, then
  `visit_and_update`'s end: the
  minimap, `hero_list_update` and `town_list_update` with −1, the cast and sleep buttons by the
  hero taken before the visit, `status_window_choose` with 1, 1, 1). `hero_list_update` with −1
  keeps the list's first slot (0x403306: no clamp), so a shorter list may end in empty slots.
- **The model** (`h3_map_view::reach::TownAfter`, `Closing::after`; `timeline::Loop::town_after`
  from `dialog_gone`, before the close's redraw): the heroes gone into a garrison and those come
  out by their records' indexes, the kingdom's heroes after (each one's row and status window) and
  the towns' status windows, as the engine's view gives them (the host's, T3b2b). A hero gone:
  in the loop's `left` (off the view and the minimap), off the mouse-over (`Hover::leave`: its
  tile hints as what lies under it, its place kept so the heroes after it keep theirs), the
  selection cleared when it was the selected one (no longer lifted, its path cleared; Sleep and
  Cast a Spell left drawn enabled with none selected, as after a hero's loss, `Buttons::left`,
  until the next choice: an entry's visit end draws them by the hero taken before the visit, still
  owned). A hero come out: after the map's heroes as a reveal's (`Loop::see`: its look, the
  mouse-over's hero there). The list's choices by their map heroes (a record's index standing on
  the map: `Loop::standing_hero`, a gone hero's old place passed over), each status window the
  view's, the path of a choice of the same map hero kept (none for one come out), the selected
  hero's slot where the list moved it; the mouse-over's hero list again (`Hover::relist`: the
  slots' hints); the towns' windows; then the close's update: the status window built again,
  forced, for the selection (the hero's, else the town's, else the date's at its first frame with
  its sound), the kind asked back to 0, the minimap; the lists and the view drawn by the close as
  before, then the visitor chosen (`Closing::select`: one come out is found on its tile). The
  stacks' moves alone (T3b1's, already played) change only the windows: the town's garrison and
  the visitor's army after the close. `Loop::map_hero` (the next day's choice by the facts' list)
  takes a hero standing first.
- *Provisional* (read, not recorded): the whole; the harness records the town screen, not the
  map after its close. The original's level-up of an entry's hero after the screen
  (`town_visit` 0x4AB3CB, the hero taken before the screen, wherever it went) stays with
  `MCL-STUB-201`.

### 7.24 The town screen's heroes' moves played (M7 T3b2b, 2026-12-07)

Taken whole by the user at its start (offered in two: the host first, then the played window
game; or the builder first; or whole).

- **The moves** (`h3_map_client::town_play::Hosted::answer`): `Ask::Heroes` through
  `Bars::command`'s `TownCommand::Heroes` and the session, as a stack's move; the facts after it
  the view's. A move the engine refuses shows T3b1's box in play too (`town_play::refusal`, by the
  error's name: GENRLTXT 276, 19, 20; before, only `town-frames --engine` showed it), the facts
  kept. `MCL-STUB-203` lifted, `Notice::TownHeroes` and its key `map.stub.town-heroes` gone.
- **The close's `TownAfter`** (`h3_map_view::engine::town_after`, *provisional*): from the
  engine's views at the opening (after its `Open`, or the entry's view) and at the close. The
  heroes gone: the viewer's map heroes before and not after, by type; the heroes come: the
  viewer's map heroes after and not before, drawn as a reveal draws a hero it never saw turn
  (`engine::played`'s `seen_heroes`: its type's class, its owner's colour, facing right; the view
  names no facing, MCL-Q58); the kingdom's heroes and the towns' windows as a turn's panels
  (`engine::panels::lists`, split from `insert` with `kingdom_heroes`: the view's hero list's
  order, each row's portrait, points and mana, each status window with its army after the
  stacks' moves). Play gives it at **every** town screen's close (the original updates the map
  whole after any, `manager_run`'s `adventure_full_update` with 1, 0: §7.23), to the replay and to
  `start`'s `Hosted` alike (the lane's TRAPS: the headless loop's), and its report names the
  heroes gone, come and listed. A hero come out is a new map hero after the map's (`Loop::see`):
  play notes it in its ids (`window::note_come_out`: the newest map hero on its tile after the
  close's run), so the engine's walks find it.
- **The loop** (`timeline::Loop::town_after`, two additions, *provisional*): the selected hero
  gone keeps its tile and facing among the map's heroes (the loop holds a selected hero's walk
  apart, `Loop::hero`, written back only at a choice); a hero come out that this view drew before
  it went in faces as it last stood (`Loop::left_facing`: the hero's own facing, `hero_place`
  0x4D7900 draws it), else as told; a row of the same map hero keeps its sleep (the hero's +0x11C:
  the engine keeps none, so a view's rows are all awake; not read whether a move writes it), a
  hero come out awake.
- **Played** (`map/games/town-heroes.window.txt` on `castle-pair`'s map): Orrin's entry, the
  visitor into the garrison, out and in again by the portraits, Exit (Orrin off the map and the
  list, none selected, the date's window); the second hero's entry, the swap by the portraits,
  back and again by Space, Exit (the second hero off the map, Orrin on the entrance facing north as
  he walked in, at the list's end, chosen); Orrin walks two tiles south. Each move the engine's,
  every frame read back exact and every change the headless loop's. `town-bars.window.txt`'s
  last step is the visitor's move into the garrison now (its notice before).

### 7.25 The hall and its builds read (M7 T4a, 2026-12-07)

T4 written in full at its start (T4a the code read, T4b recorded, T4c drawn, T4d in play); T4a
chosen by the user for this session. Read whole: `town_hall_run` 0x5D27B0, `hall_dialog_create`
0x5C9BE0 (unnamed before), `hall_dialog_fill` 0x461190's drawing (E09 T12a read its chains and
states), `hall_dialog_proc` 0x461AB0, `build_dialog_create` 0x5D55C0, `build_dialog_proc`
0x5D6810, `build_dialog_run` 0x5D5F30, `build_dialog_requirements_text` 0x5D5BE0's text,
`town_screen_show_build` 0x5D6A80 and `town_screen_build_flash` 0x5D6910; `town_grail_build`
0x5D30D0 (E09's) and `town_build` 0x5BE930's return. The engine's side (the chains, the sets, the
tests, the costs) is E09's (`rules/surveys/E09-construction.md` §1 and §2): what follows is the
drawing and the input.

- **The way in** (§7.8): a left press on the hall's building (10 to 13) on the town screen
  (`town_screen_proc` 0x5D3568: right, its description box, §7.18) runs `town_grail_build`, which
  ends in `town_hall_run` unless it built the Grail's building (not in M7). The panel's hall icon
  opens nothing (§7.8).
- **`town_hall_run`:** the hall dialog built (`hall_dialog_create` with the faction) and filled;
  the town screen's resource bar deleted and the kingdom's variant built on the hall
  (`resource_bar_create` with 1: `kresbar.pcx` at (7, 575), 738 × 22, in the viewer's colours;
  the town screen's is `aresbar.pcx` at (3, 575)); the dialog drawn whole and the screen shown at
  once (0, 0, 800, 600): **no fade, no sound**; run modal. At its end the dialog and its bar
  deleted, the town screen's bar back, `town_screen_refresh`; a chosen building (the manager's
  +0x1B8) shown and built (`town_screen_show_build`, below); the town list updated and the screen
  refreshed again.
- **The hall dialog** (800 × 600 at (0, 0); its items, ids in brackets):
  - the background [0] **by the slot count, not the faction**: `TPTHBkCs.pcx` (16 slots: the
    Castle), `TPTHBkRm.pcx` (17: the Rampart, the Fortress, the Conflux), `TPTHBkTw.pcx` (18: the
    Tower, the Inferno, the Necropolis, the Dungeon, the Stronghold); the LOD's `TPTHBKDG`, `FR`,
    `IN`, `NC` and `ST.pcx` are not used. In the **viewing player's** colours (the fill's 0x200/0xD
    to item 0, as M6's split dialog, design-m6 §6.2).
  - per slot k (the faction's `hall_slots` order, E09 §1.2): the picture [700 + k] of
    `hallcstl`, `hallramp`, `halltowr`, `hallinfr`, `hallnecr`, `halldung`, `hallstrn`,
    `hallfort` or `hallelem.def` at (x, y), 150 × 70, its frame the slot's building; the bar
    [400 + k] `TPTHBar.def` at (x − 1, y + 71), 150 × 17; the name [600 + k] at (x, y + 71),
    150 × 17, `smalfont.fnt`, colour 1, centred (align 1); the mark [800 + k] `TPTHChk.def` at
    (x + 135, y + 54), 16 × 16. **x = 34 + 97 c** (column c 0 to 6) and **y = 37 + 104 r** (row r
    0 to 4), from two local tables per faction; the rows (buildings by column, left to right):

    | faction | row 0 | row 1 | row 2 | row 3 | row 4 |
    |---|---|---|---|---|---|
    | Castle | 10, 7, 5, 16 (c 0, 2, 4, 6) | 14, 0, 6 (1, 3, 5) | 21, 18 (2, 4) | 30 to 33 (0, 2, 4, 6) | 34 to 36 (1, 3, 5) |
    | Rampart | as above | 14, 0, 17 (1, 3, 5) | 22, 24, 18 (1, 3, 5) | as above | as above |
    | Tower | | 14, 0, 22, 23 (0, 2, 4, 6) | 17, 21, 18 (1, 3, 5) | | |
    | Inferno | | 14, 0, 23, 21 | 22, 18, 24 | | |
    | Necropolis | | 14, 0, 21, 6 | 17, 22, 18 | | |
    | Dungeon | | 14, 0, 21, 22 | 17, 23, 18 | | |
    | Stronghold | | 14, 0, 23, 17 | 21, 22, 18 | | |
    | Fortress | | 14, 0, 6 (1, 3, 5) | 17, 21, 18 (1, 3, 5) | | |
    | Conflux | | 14, 0, 6 (1, 3, 5) | 21, 17, 18 (1, 3, 5) | | |

    (a slot shows its chain's next building, E09 §1.2: the hall 10 the Town Hall and on, the
    Tavern 5 the Castle's Brotherhood, the horde its upgrade, …).
  - the status bar: `TStatBar.pcx` [501] at (3, 555), 741 × 18, and its text [502] there
    (`smalfont.fnt`, colour 1, centred), empty at the opening; the title [503]: **GENRLTXT 593**
    ("Hall") at (0, 0, 800, 30), `bigfont.fnt`, colour 1, centred, never changed (VCMI: the hall
    building's name; T4b looks); Exit 0x7800 `TPMage1.def` at (748, 556), 48 × 40, frames 0 and 1,
    closing, its keys Enter and Escape.
- **A slot's look** (`hall_dialog_fill`, once at the opening; the sets E09 §1.3's: ever built
  +0x158, buildable now +0x1A8, empty for a town built today, paid +0x1A0 by the **current**
  player's resources):

  | state | the bar's frame | the mark |
  |---|---|---|
  | ever built | 0 | frame 0 |
  | buildable now and paid | 1 | hidden (0x200/6 with 4) |
  | buildable now, not paid | 2 | frame 2 |
  | not buildable now, `town_build_possible` | 2 | frame 1 |
  | not buildable now, never | 3 | frame 1 |

  The never buildable ones (a forbidden building, a second Capitol, a Shipyard without water)
  show the mark's frame 1 too.
- **The hover** (`hall_dialog_proc`, message 4; the item under the mouse, nothing again for the
  item last named, the town manager's +0x194), the status text (HallInfo.txt's lines, the
  `hall_info_texts` 0x6A7428; `%s` the building's name):
  - a slot (any of its picture, name or mark; its bar takes no hover): a town **built today**:
    GENRLTXT 224 ("Cannot build.  Already built here this turn.") for **every** slot, built ones
    too; else **standing** (+0x150, not the ever-built set the frame tests) HallInfo 4 ("%s is
    already built"); else not buildable now: the Capitol (13) while the owner holds one HallInfo 0,
    the Shipyard (6) without a boat spot HallInfo 1, never buildable HallInfo 2, else HallInfo 5
    ("Cannot build %s"); else not paid HallInfo 6 ("Cannot afford %s"), else HallInfo 7 ("Build
    %s");
  - the resource bar's areas Help.txt's short texts (as the town screen's, §7.8); Exit HallInfo 8
    ("Exit Hall"); every other item (the background, the title, the status bar, a bar) HallInfo 9
    ("Hall Options");
  - the text into [502], the status bar redrawn and (8, 556, 734, 18) shown.
- **A press** (0x200/12 or 14; the right button by the message's +0xC bit 0x200): a slot opens its
  building's dialog (`build_dialog_run`; left modal, right a held popup), its Build disabled unless
  the building is not ever built, buildable now and paid; Build ends the hall. Exit's command
  ends the hall. The resource bar: right a held box, left an OK box with Help's long text (§7.8).
  Nothing else answers.
- **The build dialog** (`build_dialog_create`; at (202, 40), 395 × 520, flags 0x12):
  `TPuBuild.pcx` [1] (in the viewing player's colours); the building's picture [2]
  (`town_hall_icon_defs` by the faction, the hall's DEFs above) at (124, 49), 150 × 70; the title
  [3] GENRLTXT 596 ("Build %s") at (0, 20, 395, 30), `bigfont.fnt`, colour 7, centred; the
  description [4] (`town_building_description` with no title, §7.18) at (32, 134, 332, 70),
  `medfont.fnt`, colour 1, align 5; the requirements [5] at (32, 215, 332, 70), `smalfont.fnt`,
  align 5; `StatBar.pcx` [6] at (7, 494), 381 × 19, and its text [7]; `Box64x30.pcx` [8] at (44,
  445) under Build 0x7802 (`iBUY30.def` at (45, 446), 64 × 30, Enter) and [9] at (289, 445) under
  Cancel 0x7801 (`iCancel.def` at (290, 446), Escape), both closing. **Build greyed** at the
  creation when the town's owner is not the current player (E09 §13: an ally's visitor), and
  (`build_dialog_run`) disabled (0x200/5 with 0x1000) by the hall's test.
  - **The cost** (`building_cost_list`: the non-zero resources in order, n of them): each the
    amount ("%d", `smalfont.fnt`, colour 1, centred) at (x, y + 40, 68, 20) and `Resource.def`'s
    frame of the resource at (x + 18, y), the DEF's width × 32; (x, y) by n: one to four in a row
    at y 340, x 164 | 124, 204 | 84, 164, 244 | 44, 124, 204, 284; five to seven in two rows at y
    303 and 377: 84, 164, 244 over 124, 204 | 84, 164, 244 over 84, 164, 244 | 44, 124, 204, 284
    over 84, 164, 244.
  - **The requirements' text** (`build_dialog_requirements_text`): the Capitol while the owner
    holds one HallInfo 0; the Shipyard without a boat spot HallInfo 1; never buildable HallInfo 2;
    else the missing ones (E09 §1.4's set) in id order as GENRLTXT 53 ("Requires:"), a newline,
    then the names joined by a comma and two spaces, wrapped by hand: after each comma and each
    name, when the line from its start (`font_text_width_raw` 0x4B57D0, every glyph's three
    spacings, the newline's too) is wider than the item (332), the character before the last name
    becomes a newline and that name starts the line; nothing missing GENRLTXT 220 ("All
    prerequisites for this building have been met.").
  - **The hover** (`build_dialog_proc`): Build GENRLTXT 596 ("Build %s"), Cancel 597 ("Don't
    build %s"), any other item empty, into [7].
  - **The popup** (a right press): Build, Cancel and their boxes hidden (0x200/6 with 6), the
    dialog held until the release (`popup_run_held`).
  - **Build** (`build_dialog_run`): the town manager's +0x1B8 the building and the cost taken from
    the current player's record; the dialog deleted, then the hall ends (its message 10).
- **The build's show** (`town_screen_show_build`; nothing for a building ever built):
  1. the view and every piece drawn, each stepping its frame (no click map), the view (0, 0, 800,
     374) shown: the screen as it stood, one frame on;
  2. `town_build_effects` (the build, the day's mark, the visits: E09 §4); the building shown is
     its return (the one built, or the upgraded horde a dwelling's upgrade made of a base horde,
     0x5BEA82); every piece's shown and hit flags by the standing set;
  3. the new piece's rectangle saved, every piece drawn again (stepped, with the click map),
     `buildtwn.82M` started, the rectangle **dissolved** from the old picture to the new in 8 steps
     of 66 ms (`screen_dissolve`, E17's; with −1 33 ms). The Rampart's and the Necropolis' halls
     11 to 13: the union of the hall's piece and its companion's (27, 28, 29), in steps of 33 ms;
     the **Conflux's** companions are built too (`hall_companions`) but not in the union: its hall
     alone dissolves (T4b looks). The Dungeon's Mage Guild 5 with the Mana Vortex standing first
     adds 10 to the manager's piece 19's frame counter (the Vortex's frames 10 to 19, §7.2);
  4. **the flash** (`town_screen_build_flash`): the new building made the hovered one (its outline
     drawn, as a hovered building's, only with the outlines option on, §7.2), then 7 steps of
     100 ms: the outline's palette entry 96 the game palette's 128 + i (§7.28), every piece drawn
     (stepped), the rectangle shown; the entry restored, every piece drawn (stepped) and shown;
  5. `wait_for_sample` on the sound (at most 4 s); the hovered building none; Exit's state 0x4008
     cleared; the panel's level creatures (+0x1CC: the upgraded one when its dwelling was ever
     built); `town_screen_refresh` (the outline gone, §7.3's click map). Every draw here steps
     the pieces' frames (ten in the show, one in each refresh around it), not §7.2's clock: T4b's
     sequence counts them.
  Then the hall's end (above): the list and the screen refreshed. Its other callers: the cheat's
  build-all, the Shipyard's ship (T6), the Grail's building.
- **VCMI 1.7.5 compared** (`CHallInterface`, `CBuildWindow`, `CBuildingRect`; the factions'
  `hallSlots`, `hallBackground`):
  - **Agrees:** every faction's rows and their chains; the box (picture, bar 1 px left and 71
    below, the name's box); the bar's and the mark's frames for built, buildable, not paid and not
    now; the hover's texts by state; Build at (45, 446); the build dialog's texts.
  - **Differs:** the backgrounds by the faction (`TPTHBKIN`, `NC`, `DG`, `FR`; the executable's by
    the slot count); the title the hall building's name (the executable's GENRLTXT 593); a never
    buildable slot without a mark (the executable's frame 1); the mark at x + 134 (+135); a town
    built today names "already built" for a built slot (the executable's GENRLTXT 224 for every
    slot); the build dialog's picture at (125, 50) (124, 49), Cancel at y 445 (446), the text
    boxes 1 px inside, a gold border for the boxes (`Box64x30.pcx`), the cost in a component box
    (the executable's table by n); the build's show a 500 ms alpha fade and the border glowing
    white to yellow (400 ms) and back (200 ms), drawn until 2 100 ms whatever the outlines option
    (the executable's 8 × 66 ms dissolve, 7 × 100 ms palette flash with the option, the sound's
    wait).
- **What T4b records** (the harness: `h3adv`'s `hall` and `slot` actions, E09 T14b; `h3map.py`
  gains `hall`, its stills over the town screen's situations, and the build's sequence in
  `town-frames`):
  - stills of the hall: each faction once (its grid, its DEF, its background: settles the title
    and the backgrounds), a non-red viewer; the five slot looks (a forbidden building, a second
    Capitol, a Shipyard without water among them); a town built today;
  - the hover's texts: each state, built today on a built slot, Exit, the background, the
    resource bar;
  - stills of the build dialog: buildable, not paid, not now with one and with several missing
    (a wrap), each refusal, every cost count 1 to 7 the factions' buildings give, an ally's town
    (Build greyed); the popup by a right press; the hover over Build and Cancel;
  - sequences: the opening and Exit (Enter, Escape) from the town screen; Cancel; a build from
    Build's press to the screen after the flash, with the outlines on and off; a Rampart hall
    (the union), a Conflux hall, the Dungeon's Mage Guild 5 with the Vortex, a horde's upgrade.

### 7.26 The hall and its builds recorded (M7 T4b, 2026-12-07)

Taken whole by the user (offered as T4b1 the stills, T4b2 the sequences). Recorded under Wine
from the situations of `clients/map/town/situations/` (new: `castle-hall`, `castle-today`,
`dungeon-guild`, `castle-horde`); the runbook's "The hall's stills" and "The town screen's
sequences".

- **The harness:** `h3map.py hall` (new): a town still's staging and opening, then the hall
  opened at the frozen clock, its hovers read, a slot's dialog opened (left) or held (right:
  the popup), its hovers read, the pointer placed and **drawn**: the cursor stands where the mouse
  poll last read it (a 33 ms grid of the clock, its x even), so the frozen clock is stepped until
  it is there (`hall_pointer`; nothing in the hall or the dialog runs on the clock). Its live
  part keeps both dialogs' items in order `[id, state, frame, label, box]` (the cost's items
  share id 65535), the town's sets, the day's mark, the resources and the hovers' labels. Its
  labels are `h3lod.label`'s with `hall` (HallInfo's lines and the buildings' names; every other
  label as it was). `town-frames` keeps the hall's and the dialog's items over the town screen
  with their frames and these labels (an id two items share left out).
- **The stills** (`map/town/hall.toml`, 31, each recorded twice, all `ok`; `kept/hall-*`): every
  faction's hall over its `-few` and `-all` town; `castle-looks` (the five looks and 18 hovers);
  `castle-today`; the build dialog of a buildable Town Hall and Tavern (its hovers), the Fort,
  Mage Guild 2 (not paid), a Guardhouse (one missing), the Portal of Glory and the Cloud Temple
  (several: the wrap), the Capitol and the Shipyard (their refusals), the Blacksmith (built), the
  Tavern's popup.
- **Settled** (§7.25's reading confirmed throughout):
  - the title is GENRLTXT 593 ("Hall"), not VCMI's hall building's name; the backgrounds go by
    the slot count (the Rampart's, the Fortress' and the Conflux's halls on `TPTHBkRm.pcx`);
  - the looks: built, the gold bar (0) and the check (mark 0); buildable and paid, the green bar
    (1), no mark (its state 2: not shown, still hit); not paid, the red bar (2) and a coin (mark
    2); not now, the red bar and the cross (mark 1); never (the Capitol held in another town, the
    Shipyard without water), the grey bar (3) **and the cross** (VCMI: none);
  - the hover's texts by state; the bar's own first column (x − 1, outside the name's box)
    HallInfo 9; a resource's area its name (Help's short text); a town built today GENRLTXT 224
    on every slot, the built and the never buildable ones too; "Build %s" is GENRLTXT 596's text
    as well as HallInfo 7's (the label says GENRLTXT 596);
  - the build dialog: Build's state 6, 14 (disabled) when the hall's test or a refusal says so;
    the popup's Build, Cancel and their boxes state 0 and no cursor drawn while held; the hover
    GENRLTXT 596 over Build, 597 over Cancel, empty elsewhere;
  - the requirements are the **transitive** set less the built ones (the Cloud Temple's: Mage
    Guild 1, the Parapet, the Golem Factory, the Mage Tower, the Altar of Wishes, the Golden
    Pavilion), in id order; the wrap leaves the space before the newline ("Golem Factory,
    \nMage Tower");
  - the cost's places as §7.25's table for 1, 2, 3, 4, 5 and 7 resources (no building costs
    six).
- **The sequences** (`map/town/sequences.toml`, `drawn = false` until ours draws them, M7 T4c;
  each recorded twice, the second `ok`; `timelines/hall-*.txt` and their live parts), the
  milliseconds after the town's click:
  - `hall-exit`: the click on the City Hall at 400 shows the hall **whole at 400** (no fade, its
    status text empty); a slot's hover writes the status at once, the cursor drawn at the next
    poll (627); Exit's click at 800 shows the town screen whole at 800 (its frame steps from
    the clock again: 950, …); opened again at 1100, Escape's press (1300) shows Exit pressed,
    its release (1350) closes the hall: Exit's keys act at the release.
  - `hall-cancel`: a slot's click at 600 shows the build dialog over the hall (its box with the
    shadow: (202, 40) to (605, 568)); Build's and Cancel's hovers (GENRLTXT 596, 597); Cancel's
    click (1000) the hall again, its status the slot under the pointer's (HallInfo 5); Enter's
    release closes the hall (1250).
  - `hall-build` (the Tavern; Town Outlines on): Build's click at 900 shows the town screen whole
    at 900 (the hall's end and the show's first draw); the **dissolve** over the new piece's
    rectangle ((0, 230) to (105, 374)) at 966, 1032, …, 1428: 8 screens 66 ms apart (step 0 is the
    old picture); at 1428 the hovered building the new one and the **flash**'s steps at 1428,
    1528, …, 2028 over the outline's box, the restore at 2128 (the hover none again, the town
    list's picture with the day's mark, the status the pointer's hover), the frame steps due
    again from 2278. The pieces' counters step at every draw of the show (+1 at 1428 and at each
    flash step, +5 from 2028 to 2128: the flash's last draw, the refreshes), not by the clock.
  - `hall-build-plain` (outlines off): the same dissolve screens; from 1428 on the screens
    differ (no outline), the flash's 100 ms steps still taken.
  - `hall-build-rampart` (the Town Hall): the dissolve over the union of the hall's and its
    companion's (27) pieces ((294, 187) to (779, 374)) in **33 ms** steps (933 to 1164), the flash
    from 1164 on (1264, 1364, …).
  - `hall-build-conflux` (the Town Hall): the hall's piece alone ((0, 164) to (234, 343)), 66 ms
    steps: its companion (built too) appears at the end's refresh.
  - `hall-build-vortex` (Mage Guild 5 with the Mana Vortex): the Vortex's piece's counter + 10
    before the dissolve (3 at 300, 16 at 900: the refresh, the show's first draw, + 10, the
    dissolve's draw), then 17 to 19 and 10 on (its frames 10 to 19 with the fifth guild); the
    fourth guild's piece hidden, the fifth's shown.
  - `hall-build-horde` (the upgraded Griffin Tower, 39, with the Griffin Bastion standing): the
    piece dissolved is the upgraded Bastion's (19, (76, 35) to (176, 178)), the Bastion's hidden:
    the building shown is `town_build`'s return. Its requirements are transitive (the Barracks
    the Griffin Tower needs: the first take found Build greyed until the situation had it).
- **Not recorded:** a viewer other than Red (the background's colours are the shared
  0x200/0xD of §7.25 and M6's dialogs); an ally's town (Build greyed: it needs an allied visit);
  HallInfo 2 (no situation forbids a building; a forbidden bit in the situations would give it).

### 7.27 The hall and its builds drawn: the stills (M7 T4c1, 2026-12-07)

T4c cut by the user at its start: T4c1 the 31 stills of §7.26 (taken this session), T4c2 the eight
`hall-*` sequences (the opening and Exit, Cancel, the build's show). Every still is drawn exact
(the whole screen's digest equal to the original's).

- **The hall** (`h3_map_view::town::hall`): the town table's `[faction.hall]` per faction (`slots`:
  `hall_slots`' order, each first building's column and row; `next`: the faction's steps of the
  switch 0x461476; `guild_top`; `name_dx`), the layout's `[hall]` (the dialog's own items, the
  backgrounds by slot count, the grid, a slot's art) and `[kingdom_bar]` (the kingdom's resource
  bar, `KResBar.pcx` at (7, 575), its amounts 76 apart). `hall::shown` is `hall_dialog_fill`'s
  chain, read again whole at T4c1 (0x461209 to 0x4616FF): a dwelling its upgrade once **ever
  built**; the guild by the **standing** levels 0 to 2, the fourth once ever built, capped by
  the faction (`guild_top`); the Fort the Citadel while the Fort **stands**, the Castle once the
  Citadel was ever built; the Village Hall the Town Hall while it stands, the City Hall while the
  Town Hall stands, the Capitol once the City Hall was ever built; the Marketplace the Silo once
  ever built; then the faction's own (the hordes by their level's upgraded dwelling ever built;
  the Castle's 5 → 22 and 6 → 17 ever built; the Rampart's 17 → 21 and the Fortress' 21 → 22 by
  either standing). A slot's look (`hall::Look`) by the ever-built set and the offer's sets, the
  bar's and the mark's frames by it; the status text (`hall::slot_text`, `item_text`) as §7.25.
- **The names' place:** the constructor's faction branches differ: the Castle's names at the
  picture's x, every other faction's one pixel left (0x5CA874's `dec ecx`; the kept boxes of all
  nine factions agree), the town table's `name_dx`. The bars and the marks are the same in every
  branch.
- **A building's dialog** (`h3_map_view::town::build`): the layout's `[build]` (its items, the
  cost's places by count, the cost items' ids the client's: 100 on and 110 on, the original's all
  65535); `build::Record` the faction's town record of the engine's ruleset by original id (the
  cost in the original's resource order, the requirements' and the supersedes' closures);
  `Record::missing` `build_dialog_requirements_text`'s set: the requirements less the ever built,
  less what any other missing one supersedes but a horde's (18, 24), in id order;
  `build::requirements` its text, read again at T4c1 (0x5D5CD2 to 0x5D5E50): the line's start
  begins at the text's (so the first line's measure holds "Requires:" and its line break's glyph),
  a comma ("," 0x660DB4) then a check, two spaces (0x68C3D0), the name, a check; a check finding
  the text from the line's start wider than the item (332) writes a line break over the
  character before the last name (at a comma's check the name before it) and starts the line
  there; `build::description` `town_building_description` with neither flag (from 30 the
  dwelling's DWELLING.TXT text, no title, no Mystic Pond's lines). Build disabled unless never
  built, buildable and paid; the popup hides Build, Cancel and their boxes, and no cursor is drawn.
- **The facts:** the hall's `Facts` by original id (the standing and ever-built sets, the day's
  mark, `TownOffer`'s three sets, the owner's Capitol, the water). The stills' (`h3-map-view
  hall`) begin the still's situation by the engine (as the dialogs' tools): the town's sets and
  `GameState::town_offer`'s `possible` and `buildable` the engine's, checked against the kept sets
  (the buildings the record has: the display pieces and companions are the screen's); the owner's
  Capitol the view's towns' `capitol`; three facts the kept part's, as the harness wrote them into
  the original's game: the treasury (the engine starts from a difficulty's row: `payable` is the
  buildable ones the kept treasury holds, the original's own test 0x46177A), the day's mark (built
  today: nothing buildable) and the boat spot. **The water is no fact of the view**: the engine
  forbids a Shipyard without water at the start (TWN-SET-011), so the view's `forbidden` cannot
  tell HallInfo 1 from HallInfo 2: **MCL-Q305** (play's T4d needs it).
- **Checked:** the items of both dialogs against the kept ones (shown, disabled, a DEF's frame,
  the box, a literal text) and the 31 screens' digests (`h3map.py drawn` over `hall.toml` as
  `hall-<id>`, ours recorded in `town/kept/drawn.txt`); the unit tests `town::hall::tests`,
  `town::build::tests` (the ruleset's records, the wrap at its three cases).
- **Not drawn yet:** Build greyed for an ally's town (the constructor's 0x20, not recorded, T4d);
  the sequences (T4c2).

### 7.28 The hall and its builds drawn: the sequences (M7 T4c2, 2026-12-08)

Taken whole by the user (offered cut at the opening, Exit and Cancel against the build's show).
Every one of the eight `hall-*` sequences of §7.26 is drawn exact (every screen ours writes equal to
the original's in effect then, and every number its timeline holds), no `drawn = false` left.

- **The model** (`town::sequence`'s `hall` module): a left click on the hall's building (10 to
  13: the click map's) asks the host for the hall's facts (`Ask::Hall`, `Screen::give_hall`:
  `HallFacts`, owned) and opens the hall at once with the opening's art (`Opening::hall`,
  `HallKit`: the layouts, the faction's slots, the record, the requirements' font, the kingdom
  bar, the pieces' sizes; none in play until T4d, so the click keeps play's notice,
  `MCL-STUB-7`). The hall takes every input: the moves its hover, a click its hover first, then a
  slot its building's dialog, Exit the hall's end; Enter and Escape press Exit, the release ends it.
  In the dialog the moves its hover, Cancel the hall again with its hover at the mouse, an enabled
  Build asks the host (`Ask::Build`, the engine's command; the facts after it given as a move's).
  The frame steps wait while the hall is up and during the show; the mouse poll's cursor runs
  (the hall's cursor is the map's arrow, `hall_pointer`'s grid as the town's).
- **The hall's end** (`town_hall_run`): the town the topmost, the screen refreshed, the list
  updated and the screen refreshed again (each draw steps every piece's counter), then the frame
  steps due at once (a late step's catch-up: `hall-exit`'s 3 + 4 at 800, `hall-cancel`'s at 1 250).
  **The town's hover runs again only where the mouse moved since the town's last hover** (the
  town's `seen` point): Exit's click at (772, 576) leaves the status bar empty (the hover there);
  Escape and Enter leave the opening click's "City Hall" (the mouse stayed, or moved to a bar slot
  without an army, whose hover keeps the text); a build's show runs it at its end ("Empty" over
  `hall-build`'s lower bar).
- **The build's show** (`town_screen_show_build`, `Display`): at Build's millisecond the hall's
  end's refresh, the show's first draw (whole on the screen: `Screen::view`), the facts after the
  build taken (the view's pieces kept with their counters, their shown flags by the new standing
  set, the new click map; the panel takes them at the show's end), the Dungeon's Vortex + 10 for
  the fifth guild, the second draw unseen; from one step on the rectangle of the building shown
  (`town_build`'s return: an upgraded dwelling beside its standing base horde shows the upgraded
  horde) blended from the screen at the show's start, k eighths at k steps (66 ms; the Rampart's
  and the Necropolis' halls with their companion's piece (+16) in 33 ms; the Conflux's alone);
  at the dissolve's end the flash: the building hovered (its outline with the option), seven steps
  of 100 ms each a draw with the outline's colour flashed, then the restore, nothing hovered, the
  refresh, the list, the refresh again, the panel's new facts, the hover where the mouse moved and
  the late steps (two: due 150 later). The flash's rectangle is the dissolve's.
- **The flash's colours, read again:** `town_screen_build_flash`'s offsets are into palette
  objects whose colours start at +0x1C (E17 §7's DEF palettes): the outline's entry +0xDC is
  **96** (every outline's pixels; not 110), `game_palette16`'s +0x11C to +0x128 are `game.pal`'s
  **128 to 134** (a gold ramp; not 142 to 148). §7.25 and the address map corrected. Ours names a
  flashed outline `<outline>@<entry>.pcx` (`town::flashed`), which the client makes of the outline
  and `game.pal` (`town::flash_picture`, `Batch::add_picture`).
- **The facts** in the replay (`town-frames`): the hall's from the engine as the stills' (§7.27),
  its town found by the sequence's anchor (play's list orders Red's towns its own way, MCL-Q38:
  `castle-hall`'s Ashford is the original's second, the engine's first); a build the engine's
  `TownCommand::Build`, the treasury paid on the resource bar at Build's millisecond, the facts
  after it play's (no live part is kept after a build) with the panel's picture and the town list
  the screen's own (`TownShown::keep_panel`: `town_screen_refresh` leaves the picture as the load
  drew it; the list's slot of the town shows the day's mark).
- **An engine bug found** (`hall-build-horde`, fixed cross-lane with the user's consent):
  `h3_towns::build`'s refusal offered any building automatic with an upgraded horde that
  supersedes it as that horde, so an upgraded dwelling (39) beside its standing base horde (18)
  was refused as `OfferedAs(19)`, and 19 requires 39: never buildable. Only a horde is offered as
  its upgraded horde now (TWN-BLD-003); the adventure replays and the bot reports unchanged.
- **Not drawn yet:** the hall in play (T4d); a right press in the hall (the popup; recorded as a
  still only), the kingdom bar's boxes, the dialog's keys. *Since T8 (R2-2):* the popup (held until
  the right button's release, the hall's hover at the mouse then, no cursor) and the dialog's keys
  (Enter presses an enabled Build, Escape Cancel, each acting at the release, as the Blacksmith's)
  are modelled and played, provisional (M7's review list); the kingdom bar's boxes since §7.82.

### 7.29 The hall in play (M7 T4d1, 2026-12-08)

T4d cut by the user at its start: **T4d1** the hall and its builds on the town screen in play,
**T4d2** the map's side (the town's picture after a Fort or the Capitol and the town list's
portrait at the close, §7.23), Build greyed in an ally's town, a Fort's play game. MCL-Q305
answered (a) with the user (the engine's view tells the boat spot, `cross-lane`); MCL-Q300's ship
left open (a dynamic fact: every hero's or boat's move onto or off a town's spot would need a
`TownChanged`, the move's hot path).

- **The engine's fact** (`cross-lane`, the town lane's view and the server lane's wire, the
  user's consent): `h3_game::TownBuildingsView::water` (`StaticMap::town_boat_spot`, TWN-SET-011),
  the owner's (and an ally's visitor's player's) as the rest of the buildings; fixed at the start,
  never told by itself; `wire::game::TownBuildings::water`, protocol **v122** (v121 E24 M8 T2c3b's at the merge). TWN-VEW-004
  amended. Checked against the original: the hall's stills (`h3-map-view hall`) and the replay
  (`town-frames`) take it from the engine's view now and fail where it differs from the kept
  part's spot for a faction with a Shipyard. **Found:** the original keeps a town's spot (+0x8)
  only for a faction with a Shipyard: by the same sea the `-all` stills' Castle, Conflux,
  Fortress and Necropolis keep (17, 22), the Rampart, Tower, Inferno, Dungeon and Stronghold none,
  while the engine's spot is the map's for every town. Only a Shipyard's slot reads it (the hall,
  the town screen's ship), so nothing shown differs; the view's fact stays the map's.
- **The facts** (`h3_map_view::town::played::hall`): the buildings standing and ever built by the
  town record (`h3_towns::Town::standing`; not the screen's own display pieces and companions,
  `played::of`'s), the hall's offer the session's (`Session::offer`, `GameQuery::TownOffer` through
  `Host::query`: possible, buildable, payable by original id; payable the engine's treasury test,
  not the kept treasury the replay's stills need), the day's mark, the owner's Capitol and the
  boat spot the view's, the viewer's colour play's. `played::build_index`: a building's index in
  its faction's record (`TownCommand::Build`'s).
- **The art** (`h3_map_client::town_play::Halls`): each faction of the viewer's list once, at the
  opening (its record from the session's rules, its pieces' sizes decoded through the kit, the
  requirements' font), lent as a `HallKit` with the town tables and layout; given at the opening
  (`Opening::hall`) and at each switch (`Screen::give_hall_kit`). The kingdom's resource bar over
  the hall from the view's treasury (`Facts::kingdom`, the town layout's `kingdom_bar`).
- **Hosted** (`Hosted::answer`): `Ask::Hall` gives the hall's facts (a fact that does not read: the
  click falls to the notice, the screen refusing the hall without its facts); `Ask::Build` sends
  `TownCommand::Build` through `Session::manage`, the facts after it the view's with the panel's
  picture and the list as the load drew them (`TownShown::keep_panel`, §7.28), the show the
  model's; the screen composed by `Kit::compose_hall` while the hall is up, the dissolve by
  `Kit::compose`. Every left press over the hall or during a show taken at its release as a click
  (no list arrow, slot or resource bar press there). An engine's refusal of a build is told in the
  report and the click dropped, the dialog kept: the hall's own facts offer no build the engine
  refuses (`build_dialog_run` refuses nothing, so the original has no box for it).
- **The model** (found by play's hosting): a switch was found under the hall (Up, Down, a list
  slot's point): `Screen::switch_place` finds none while the hall is up or a build's show runs.
- **Played** (`map/games/town-build.window.txt` on `castle-hall`'s map): Ashford opened from the
  town list, the hall, the Tavern's dialog, Build, the show, the hall again (built today), Exit,
  the map; every frame read back exact and every change the headless loop's.
- **Left** (T4d2): the map at the close (the town's picture, the town list's portrait with the
  day's mark), Build greyed in an ally's town (the constructor's 0x20 for an owner not the current
  player), a Fort's or the Capitol's play game.

### 7.30 The map at a build's close; an ally's town (M7 T4d2, 2026-12-08)

T4d2 offered cut at the map's side against an ally's town (play hosted only the viewer's own
towns); the user took it whole and answered MCL-Q306 (the hall's offer at an ally's town: none,
every building greyed, a harmless deviation) and MCL-Q307 (the visitor's gift into an ally's
garrison: the engine, `cross-lane`).

- **Read** (the map at the close): `town_build_effects` 0x5BEDE0 gives the town's object a new
  picture at the build itself (`object_template_redraw` 0x4C9990: a copy of its template, its DEF
  by the buildings, `town_picture`'s lists) when the Capitol stands now and not before, or a first
  fort level (the Fort, Citadel or Castle: 7, 8, 9) where none stood (0x5BEE0A to 0x5BEE57 before
  `town_build`, 0x5BF03F to 0x5BF0B8 after); a Citadel or Castle over a Fort changes nothing.
  Nothing draws the map under the screen: the close's `adventure_full_update` 0x417420 draws it
  whole, the town list (`town_list_update`: its portraits by faction, fort and day's mark), the
  status window, **the resource bar** (`resource_bar_update` 0x403F00: a build's cost spent) and
  the view with the new picture.
- **The model** (`h3_map_view::reach::TownAfter`, `engine::town_after`, `Loop::town_after`): the
  close's `rows` (the town list's rows after, the view's: each `KingdomTown` by its place, a place
  past them kept), `pictures` (each town whose picture by its fort and Capitol, `engine::town_drawn`
  as a start's, differs between the views before and after the screen, by its object in the art:
  a town of its faction, `Drawn` with no `own`) and `resources` (the kingdom's after). The loop
  sets the rows and the resources (the drawn kingdom's too) and appends the pictures to the view's
  `pictures` (a reveal's random objects' since E24 M5 T9a: a town may now be named twice, the
  painter applying the list in order, the later picture last), shown from the close's draw.
- **An ally's town at its visit** (read): `town_visit` 0x4AAFD0 opens the town screen for a
  human at a town of its team; `town_screen_init` sets `town_screen_list_place` to the town's
  place in the screen player's list, −1 for an ally's (`player_town_index` 0x4BAA10), and
  `town_dialog_create` the list's top to the place less one kept within 0 and the count less
  three: 0. With −1 the list's frame is hidden; a slot's press switches to that town; **Up**
  nothing (0x5D49D9: the place not above 0); **Down** the list's first town (0x5D491F: −1 below
  the count less one), the top moved down one while three are below it, as from any place (its
  frame then out of view with more than three towns). The bars' owner tests
  (`town_garrison_hover` 0x5C7400): the selected slot itself views it whoever's (0x5C747C; T9,
  §7.93: reached only for a stack of the player's own, 0x5C7B53); a
  stack of another player's bar selected, the hover with nothing selected (0x5C74EE); the same
  creature merges only into its own owner's bar (0x5C7532), else the empty target's way: an empty
  target a move or a split whatever its bar's owner (0x5C7609 to 0x5C76FA), a held one of another
  owner the select (0x5C7700); Split enabled by a select of the current player's bar alone
  (0x5D4C91). The portraits (`town_hero_hover` 0x5C7250): between the ally's garrison hero and the
  visitor no move, TCOMMAND 9 ("Cannot move allied heroes to garrison.") with no mode. The hall
  marks the town's buildable set by the current player's treasury; the build dialog greys Build at
  its creation for a town not the current player's (`build_dialog_owner_test` 0x5D5AE2).
- **Built:** `played::visited` (the town at an anchor not the viewer's whose buildings the view
  shows: an ally's at its visit, TWN-VEW-004) and `played::outside` (its facts with no place);
  `TownShown::ally` and `hover::Facts::ally` (its upper bar another player's); `town_play::Facts`
  holds such a town after the list's (`listed` the list's count, `opened` to find it again after a
  change: `Facts::reopened`); the model's Down from no place, the bars' owner tests
  (`Screen::bar_hover`, Split), `garrison::Hints::heroes`' (TCOMMAND 9, the key
  `map.garrison.hint.allied-heroes`), `hall::Facts::own` (Build greyed). **MCL-Q306 (the user):**
  no offer at an ally's town (the engine's is the owner's), so every building not built is never
  buildable there (the grey bar, the mark's frame 1, HallInfo 2): a harmless deviation from the
  original's marks. **MCL-Q307 (the user, `cross-lane`):** the engine admits the visitor's gift
  into an ally's town's upper bar (its garrison, or its garrison hero's army) as the original
  (`h3_adventure`'s `ally_held`; listed by `h3_game::legal`'s `town_partner`; a garrison hero's
  slot told to its owner; TWN-ROW-001 amended); nothing taken, merged or swapped (ADV-GAR-003).
- **Played:** `map/games/town-fort.window.txt` (`castle-hall`: Ashford's Fort built, the map after
  the close: Ashford drawn fortified, its list slot and status window with the Fort and the day's
  mark, the resource bar 20 wood, 20 ore and 5 000 gold less) and `town-ally.window.txt`
  (`ally-play`, a situation of its own: Blue's Elmwood entered by Red's hero, Blue Red's ally, Tan
  their enemy: the screen outside the list, the Griffins given into Blue's garrison, the hall
  greyed, the Tavern's dialog with Build greyed, Down to Ashford); every frame read back exact and
  every change the headless loop's; the five earlier town games too.
- **Left:** the hero screen of an ally's garrison hero (mode 4 over the ally's portrait: play's
  hero screen is the viewer's, M6's; built at T9, §7.93); an ally's dwellings and windows (T5, T6; the engine sells an
  ally's visitor nothing, TD-11); `MCL-STUB-7`'s notice for the other buildings' windows.

### 7.31 The fort's window and the Mage Guild read (M7 T5a, 2026-12-08)

T5 written in full at its start (T5a the code read, T5b recorded, T5c drawn, T5d in play); T5a
taken whole by the user. Read whole: `fort_dialog_create` 0x5D86F0 (named here; 17 KB of
unrolled item creation, its items listed by a throwaway script over `exe.py fn --all`, not
committed), `fort_dialog_fill` 0x5DD390, `fort_dialog_proc` 0x5DCF80, `fort_dialog_hover`
0x5DCBF0, `fort_dialog_hire` 0x5DCE50 again, `town_screen_proc`'s fort case (0x5D359A to
0x5D3691) and its dwellings' and hordes' cases again (0x5D34E1, 0x5D3DF0, 0x5D3EC4; E09 T21's);
`mage_guild_dialog_create` 0x5CC980 (its items), `mage_guild_dialog_proc` 0x5CE370,
`mage_guild_dialog_hover` 0x5CE1C0, `mage_guild_open` and `mage_guild_dialog_fill` again (E09
T42a's, here their drawing), `castinfo_load` 0x5B96C0, `dialog_proc_default` 0x5FF820 and
`dialog_right_click` 0x5FF790 (the right press). The engine's side (the growth, the guild's draw,
learning, the book) is E09's (`E09-growth.md` §7, §8; `E09-guild.md` §3, §6, §12, §13). The
press's subtypes: 12 the left, 14 the right (with +0xC's 0x200; `fort_dialog_proc` picks the
resource bar's box style by the subtype alone).

**The fort's window**

- **The way in:** a left press on the Fort, Citadel or Castle (7 to 9) on the town screen
  (`town_screen_proc` 0x5D359A; right, its description box, §7.18): the window built and filled
  (`fort_dialog_fill` is the town manager's, the window its argument), a kingdom resource bar
  made on it (`resource_bar_create` with 1, as the hall's, §7.25: `kresbar.pcx` at (7, 575); the
  town screen's own bar stays, the screen's +0x1B0 pointed at the window's while it runs), every
  item drawn to the screen (`dialog_redraw` with the screen, every id), the frame deadline set to
  now + 100 ms, run modal: **no fade, no sound** on the path read. At its end the screen's bar
  pointer back, `hero_screen_view_only` 0x6AA9D8 cleared (the fill set it), the bar and the window
  deleted, `town_screen_refresh`.
- **Seven or eight rows:** eight (the window's +0x60) in a Dungeon whose Portal of Summoning (22)
  stands (+0x150) and holds a creature (+0x3C not −1; `portal_of_summoning_week` is drawn first
  when it holds none yet, E09 `E09-growth.md` §5, so the window's opening may draw the Portal's
  week). The background [0] `TPCastl8.pcx` for eight, else `TPCastl7.pcx`, 800 × 600, in the
  viewing player's colours (0x200/0xD). Row k's place (X, Y): (14, 43), (408, 43), (14, 176),
  (408, 176), (14, 309), (408, 309) for rows 0 to 5; row 6 (14, 442) with eight rows, else
  (210, 442); row 7, the Portal, (408, 442).
- **A row's items** (ids in brackets; `smalfont.fnt`, colour 1 for every text):
  - the dwelling's picture [1 + k] (`town_hall_icon_defs`, the hall's DEFs by faction, §7.25) at
    (X, Y), 150 × 70, its frame the building 30 + i of the row's index i (the Portal's 22);
  - the building's name [9 + k] (`town_building_name`) at (X, Y + 72), 150 × 20, centred;
  - the count [33 + k] at (X, Y + 90), 150 × 20, centred: GENRLTXT 218 ("Available: ") and the
    index's count (+0x16 + 2i) by "%s %d", so **two spaces** before the number, only when the
    dwelling 30 + i was ever built (+0x158), else empty; the Portal's its count (+0x40);
  - the creature's plural name (its record +0x18) [25 + k] at (X, Y − 19), 150 × 20, centred;
  - the creature's background (`fort_creature_backgrounds` 0x68A2F8: `TPCasCas`, `TPCasRam`,
    `TPCasTow`, `TPCasInf`, `TPCasNec`, `TPCasDun`, `TPCasStr`, `TPCasFor`, `TPCasEle.pcx` by
    faction; the Portal's by its creature's town; under RoE rules the elementals 112 to 115 take
    index −1, the word before the table) at (X + 155, Y − 17), 100 × 120, no id; the creature's
    own DEF (its record +0xC) over it, 99 × 119, no id, frame 0, flags 0x12, animated (below);
  - `TPCaInfo.pcx` (the six stats' icons) at (X + 257, Y − 18), 23 × 121, no id;
  - six labels at (X + 286, y), 91 × 30, left: GENRLTXT 191 "Attack" [57 + k] at y = Y − 17, 192
    "Defense" [65 + k] at Y + 3, 200 "Damage" [73 + k] at Y + 24, 389 "Health" [81 + k] at Y + 44,
    194 "Speed" [89 + k] at Y + 65, 195 "Growth" [97 + k] at Y + 85; each label's value in the
    same box, right-aligned, made before it: [41 + k], [49 + k], [105 + k], [113 + k], [121 + k],
    [129 + k] ("%d"; the damage "%d" and "-%d" when the high differs; the growth
    `town_dwelling_growth` of the index only when its dwelling was ever built, else empty; the
    Portal's growth the text "0");
  - the row's area [17 + k] (`dialog_area_create`) at (X − 4, Y − 21), 386 × 126, made after the
    pictures and names and before the values and labels: a press or hover there answers as the row
    except on a label (and a value, which lies under its label). The labels' boxes overlap by 10
    px; the later kind lies above.
- **The window's own items:** the title [0] at (0, 0), 800 × 30, `bigfont.fnt`, colour 1,
  centred: the standing fort building's name (`building_names_neutral` 0x6A64E4 at 7 when the
  Fort stands, else 8 when the Citadel stands, else 9; the window's +0x88); `TStatBar.pcx` [137]
  at (3, 555), 741 × 18, its text [138] in the same box, centred; Exit [0x7800] `TPMage1.def` at
  (748, 556), 48 × 40, Enter, closing.
- **The rows' creatures** (the town manager's +0x1CC, which `town_screen_load` and the build's
  show keep, §7.25, and the fill sets again): level i's index i + 7 when its upgraded dwelling
  (37 + i) was ever built, else i; `town_creatures` by the faction. Every row shows its creature,
  its name, its picture and its stats whether its dwelling stands or not: only the count and the
  growth wait for an ever-built dwelling. The stats are the creature table's own (attack +0x54,
  defence +0x58, damage +0x5C and +0x60, health +0x4C, speed +0x50): no bonus.
- **The frame clock** (`fort_dialog_proc`, at every message): once the clock passes
  `frame_deadline` 0x698998, the deadline moves on by 100 ms or by the lateness when more (§7.2's
  with 100 for 150); each row's creature DEF steps (`dialog_creature_step`: its group's next
  frame, after the last a group drawn by the weights, E17 M6 T2a1), the seven and the Portal's
  (the window's +0x68 to +0x84), and every item is drawn to the screen. The draws use the game's
  generator: T5b's sequences need a seed.
- **The hover** (`fort_dialog_hover`, message 4; nothing again for the place the town manager's
  +0x194 and +0x198 last named): a label [57 to 104] CastInfo.txt's line of its kind
  (`castle_info_texts` 0x6A5C28: "Attack Skill", "Defense Skill", "Damage per Attack", "Health",
  "Speed", "Growth per Week"; the Portal's labels too); a row's area [17 to 23] GENRLTXT 17 and
  the row's creature's plural name by "%s %s" ("Recruit Pikemen") when the dwelling was ever
  built, else empty; **the Portal's area [24] empty**; the resource bar [1001 to 1015] Help.txt's
  short texts; Exit "Exit %s" (CastInfo's line 6) with the title's name; any other item empty.
  The text into [138], items 137 and 138 drawn, (10, 556, 726, 19) shown.
- **A press:** on a row's area or any of its six labels `fort_dialog_hire` with the row (E09 §8):
  when the row's dwelling 30 + i was ever built, the town's hire (`recruit_dialog_init_town` with
  the index and 1: M6's recruit dialog, design-m6 §6.4, over the window) run, the window's bar
  redrawn and the row's count set again; else nothing. The Portal's area or labels: the Portal's
  hire (`recruit_dialog_init` with `town_garrison_army`, the creature +0x3C and its count +0x40,
  as `town_portal_hire`'s without its week's draw), its bar and count again. Nothing else is
  redrawn by the hire: the next frame step draws the window whole. The resource bar: an OK box
  (12) or a held box (14) with Help's long text. **A right press opens the hire too:**
  `dialog_proc_default` gives it first to `dialog_right_click`, which answers only an item with a
  right-click text or a hint, and no item of the window has one, so the press reaches the
  window's switch, which never tests the button (a reading: T5b records it; VCMI shows the
  creature's window). Exit's command ends the window.

**The dwellings from the town screen** (E09 §8's paths, read again for the screen): a left press
on a dwelling 30 to 43 (0x5D3EC4) or a horde 18, 19 (0x5D34E1), 24, 25 (0x5D3DF0) builds the
town's hire of its index at once (`recruit_dialog_init_town` with 1; no ever-built test: a
standing building's piece is the click), runs it, then `town_screen_refresh`; a right press its
held popup (`dwelling_popup_town`, §7.18). The hire is M6's recruit dialog (design-m6 §6.4; this
queue's inbox: a town's closes after any purchase); the fort's is the same dialog over the fort's
window, which stays (the town screen refreshed only at the window's end).

**The Mage Guild**

- **The way in** (`mage_guild_open`; E09 `E09-guild.md` §6 read the offer): a left press on a
  guild level 0 to 4 (`town_screen_proc` 0x5D3572). The book's offer first, only for a player
  with both human flags whose hero (the visitor, else the garrison hero) carries no spell book:
  below 500 gold an OK box GENRLTXT 214 **with the spell book's picture** (type 8, subtype 0) and
  **no window**; else a question GENRLTXT 215 with the same picture: No (0x7806) no window; Yes the
  book given (`hero_give_artifact`), 500 gold taken, then the window. Both boxes at the default
  place (x, y −1). (The campaign's Yog, GENRLTXT 737 with no picture and no window: not in M7.)
- **The window** (`mage_guild_dialog_create`, vtable `mage_guild_dialog_vtable` 0x6437DC; 800 ×
  600 at (0, 0)): `TPMage.pcx` [0], a 16-bit picture (`dialog_picture16_create`; the fill sends
  it the viewing player's colours, 0x200/0xD, as every town window's background); the guild's
  picture [1] (`mage_guild_pictures` 0x68A31C: `TPMageCs`, `TPMageRm`, `TPMageTw`, `TPMageIn`,
  `TPMageNc`, `TPMageDn`, `TPMageSt`, `TPMageFr`, `TPMageEl.pcx` by faction) at (332, 76), 141 ×
  217; per level L 0 to 4 and slot s the scroll [10 + 6L + s] (`TPMageS.def`) and the spell
  [40 + 6L + s] (`spellscr.def`, made after) at the same place, 83 × 61: L 0's six at y 445, x
  222, 312, 402, 520, 610, 700; L 1's five at x 48, y 53, 147, 241, 335, 429; L 2's four at
  (570, 82), (672, 82), (570, 157), (672, 157); L 3's three at x 183, y 42, 148, 253; L 4's two
  at (491, 325), (591, 325). `TStatBar.pcx` [2] at (9, 556), 734 × 18; its text [3] at (8, 556),
  736 × 18, `smalfont.fnt`, colour 1, centred; Exit [0x7800] `TPMage1.def` at (747, 556), 48 ×
  40, Enter, closing. No title.
- **The fill** (`mage_guild_dialog_fill`, E09 §6): a level's slots `guild_spell_slots` (5, 4, 3,
  2, 1), one more in a Tower with the Library (22) ever built, none when the map forbids the
  level's building (`town_building_allowed`); a slot below the count (+0xBC, the spells shown)
  keeps its scroll at frame 0 and shows its spell's frame (70, the "all spells" scroll, in a
  Conflux whose Aurora Borealis (26) was ever built); a slot below the slots but not the count
  its scroll at frame 1 (the empty scroll), its spell hidden (0x200/6); past the slots both
  hidden.
- **Shown** (`mage_guild_open`): the town screen's resource bar deleted and a kingdom bar made on
  the window (as the fort's), the screen's +0x1B0 pointed at it, every item drawn, the screen shown
  at once (0, 0, 800, 600): **no fade, no sound**; run modal. At its end the pointer back, the
  window's bar and the window deleted; then `town_heroes_learn_spells` with 0 (both heroes: a book
  just bought teaches at once, E09 §12) and `town_screen_refresh`.
- **The hover** (`mage_guild_dialog_hover`; message 4, nothing again for the item the window
  manager's +0x3C named): a scroll or spell item [10 to 35, 40 to 65] shown: in a Conflux with the
  Aurora GENRLTXT 715 with its name ("The Aurora Borealis makes all spells available.", the empty
  scrolls too); else below the count the spell's name (+0x10); else empty; Exit GENRLTXT 594
  ("Exit Mage Guild"); any other item empty, **the resource bar too**. The text into [3], items 2
  and 3 drawn, (8, 556, 736, 18) shown.
- **A press** (`mage_guild_dialog_proc`): on a scroll or spell item, in a Conflux with the Aurora
  GENRLTXT 715 (no picture, the empty scrolls too); else below the count the spell's basic
  description (+0x78) with its picture (type 9); else nothing. The left an OK box, the right a
  held box (style 4; `dialog_right_click` passes it on: no item has a text). **The resource bar
  answers nothing** (no branch for 1001 to 1015, unlike the fort's and the hall's). Exit's
  command ends the window.

**VCMI 1.7.5 compared** (`CFortScreen`, `CMageGuildScreen`, `CCastleBuildings::enterMagesGuild`):

- **The fort agrees:** the rows' places and areas (386 × 126 from (10, 22)), the seventh row in the
  middle unless the Portal makes eight (`TPCASTL7`, `TPCASTL8`), `TPCAINFO` and the building's
  picture in a row; the creature the upgrade once its dwelling is built; the six labels and their
  hovers (CastInfo's lines); "Recruit %s" over a built row, nothing over an unbuilt one; a press
  on a built row its hire, an unbuilt row nothing; the title the fort's name; Exit "Exit %s".
- **The fort differs:** a right press VCMI's creature window (the reading: the hire); the count
  "Available: " and the number with one space (two); the growth shown for an unbuilt dwelling
  (empty); the values' boxes 96 × 18 from (X + 283, Y − 17), steps 20 and 21 (91 × 30 at X + 286,
  the same steps); the status bar (4, 554, 740, 18) ((3, 555, 741, 18)); the Portal's row hovered
  as any (empty over its area).
- **The guild agrees:** the 20 places, the guild's picture at (332, 76), `TPMAGES` frame 1 for an
  empty slot, `SPELLSCR` frame 70 and GENRLTXT 715 for the Aurora, the spell's name on hover, its
  description and picture left in an OK box and right in a popup, Exit's hover, Yog's refusal.
- **The guild differs:** below 500 gold VCMI opens the window and shows GENRLTXT 214 without a
  picture (the reading: the box with the book, no window); No opens the window (none); Exit at
  (748, 556) ((747, 556)); the status bar (7, 556, 737, 18) ((9, 556), the text (8, 556, 736,
  18)); the Aurora's scroll on every slot of the type's levels (the reading: frame 70 below the
  count, the other slots empty yet answering 715).

**What T5b records** (the harness: the town screen's situations; `h3map.py` gains `fort` and
`guild` stills as `hall`, their sequences in `town-frames`):

- the fort's stills: each faction once with rows of every state (not built, built, upgraded
  built), a Citadel's and a Castle's title, a Dungeon whose Portal holds another faction's
  creature (eight rows), a non-red viewer; the hover's texts: each label's kind (one point in an
  overlap), a built and an unbuilt row, the Portal's area and a label, Exit, the resource bar, a
  value under its label;
- the fort's sequences: the opening and Exit (Enter) from the town screen; the creatures' animation
  for a few seconds (a seed); a left press on a built row (the hire over the window, a purchase,
  its close, the count and the bar after); a right press on a built row (the reading's hire); a
  press on an unbuilt row (nothing); the Portal's hire; an ally's town's fort at its visit (the
  hire viewed only, `recruit_dialog_init_town`'s +0x4C);
- the guild's stills: each faction's picture with levels 1 to 5, a level not yet built (empty
  scrolls), a level the map forbids (none), a Tower with the Library (six, five, four, three,
  two), a Conflux with the Aurora; the hover's texts: a spell, an empty scroll, the Aurora's, Exit,
  the resource bar (the reading: empty);
- the guild's sequences: the opening and Exit; a left and a right press on a spell; the Aurora's
  press; the book's offer: Yes (the book, 500 gold, the window, the hero's spells after), No (no
  window), below 500 gold (the box, no window);
- the town screen's hires: a left press on a dwelling and on a horde (the hire over the screen, a
  purchase closing it, the refresh), beside M6's recorded recruit dialog.

The engine's facts for T5c and T5d are there: the creatures' stats and a dwelling's growth from the
ruleset (`town::growth`, §7.17), the built set, the available counts, the Portal, the guild's slots
and the Aurora from the view (`TownBuildingsView`), the hero's book from its view, `BuySpellBook`
(E09's; its learning in the engine's events, §12's trigger after the guild). No question opened.

### 7.32 The fort's window and the Mage Guild recorded (M7 T5b, 2026-12-08)

T5b taken whole by the user. The harness (the runbook's "The fort's and the guild's stills"):
`h3map.py fort` and `guild` (`window_capture`, `check_window_entry`, `run_window`: a town still's
staging, the window opened by a click on its building where the screen's hover names it,
`h3adv.open_window` and `hovered_point`; the Rampart's Mage Guild 5's status text did not match
its name for `building_point`), their live parts `kept/fort-<id>.toml`, `kept/guild-<id>.toml`
(the window's items in its order, the fort's creatures' group and frame by row, the hovers, what a
press or the book's offer opened); `h3lod.label`'s `hall = "window"` (the hall's records, CastInfo's
lines, the spells' basic descriptions; no other kept label changed); a still's and a sequence's
`seed` (**the guild's spells are the start's draw**: the first guild run's digests differed
between runs; the fort's creatures draw their groups); `town_state` keeps the two windows' items
over the town screen and the fort's creatures apart (`creatures`), `town_overdue` runs the fort's
due step; a situation's town takes `forbidden` (`h3-map-view`'s `TownSpec::forbidden`, the map's
forbidden bits).

- **Situations:** `castle-mixed` (every row state, a guild of level 2), `castle-forbidden` (guild 1,
  level 3 forbidden), `conflux-guild` (no Aurora), `castle-book` and `castle-book-poor` (a Knight on
  the entrance from the start, 20 000 and 400 gold).
- **Recorded:** `map/town/fort.toml`'s 25 stills (every faction's window over its `-few` and `-all`
  town, the Citadel's title, the eight rows, the mixed rows and their hovers, a hire by a left and
  a right press, a press on an unbuilt row, the Portal's hire) and `guild.toml`'s 18 (every
  faction's guild, the plain Conflux, a forbidden level, a level not built, the Library, the Aurora,
  a spell's boxes, a press on an empty scroll, the book's two boxes), each twice, the second run
  `ok`; twelve sequences (`fort-exit`, `fort-hire`, `fort-right`, `fort-portal`, `guild-exit`,
  `guild-boxes`, `guild-aurora`, `guild-book-yes`, `guild-book-no`, `guild-book-poor`,
  `town-hire`, `town-hire-horde`), twice, the second run `ok` (`drawn = false` until T5c).
- **Settled** (§7.31's reading, throughout): seven rows with the seventh in the middle, eight with
  the Portal's (its creature on its own town's background, its growth "0"); the title the standing
  fort's name; every row's creature, name, picture and stats whether built or not, the count
  ("Available:" and **two spaces**) and the growth only for an ever-built dwelling; the labels'
  overlap answered by the later kind (Defense over Attack); a built row's "Recruit %s", an unbuilt
  row's and the Portal's area silent; the frame clock at 100 ms from the click, caught up after a
  modal hire by the lateness; **a right press on a row opens its hire** as a left one (VCMI's
  creature window differs); a two-creature town hire closed after Recruit, the Portal's
  one-creature hire too; the row's count and the window's bar after it. The guild's twenty places,
  the empty scroll (frame 1), nothing for a level the map forbids or the faction lacks, the
  Library's six to two, the Aurora's frame 70 and GENRLTXT 715 for every scroll; the spell's name
  on hover, its description with its picture left in an OK box and right in a held box; **the
  resource bar silent** and an empty scroll silent; the book's GENRLTXT 215 and 214 **with the
  book's picture**, Yes the book (500 gold) and the window, No and too little gold no window. The
  town screen's dwelling and horde open their hire at once; a purchase closes the town's dialog,
  the screen refreshed with the garrison's stack.
- **Found:** the first `fort-portal` take's Close click after the hire fell on the fort's sixth row
  (the Portal's dialog had closed after Recruit) and opened that row's hire: the sequence ends at
  Exit now.

### 7.33 The fort's window and the Mage Guild drawn: the stills (M7 T5c1, 2026-12-09)

T5c offered cut at the stills and the sequences (T4c's shape); the user took T5c1, the 43 stills.
**41 exact**; the guild's two book stills (`castle-book`, `castle-book-poor`: the offer's box over
the *town screen*, its hover outline and status text under it) go to T5c2 with the `guild-book-*`
sequences, the town sequences' machinery (`town-frames`), which draws a box over the town screen.

- **The fort** (`h3_map_view::town::fort`, the layout's `[fort]`): `rows` the seven levels' (a
  level's creature the upgrade once its upgraded dwelling was ever built, its building 30 + the
  index; the count and the growth only once 30 + level was ever built) and the Portal's; the
  creatures' stats the battle part's (`rules.battle().creature`), their numbers and DEFs the
  battle's asset tables'; `growths` the engine's `h3_towns::growth` by index (a level's growth at
  its current index, 0 at the other: the original's cells too), MCL-Q303's inputs none.
  `Fort::open` the constructor's order read from the kept items (the background and the title,
  then each kind row after row: the stats' icons, the creatures' backgrounds, the names, the
  counts, the pictures, the creatures (**the Portal's first**), the plurals, the areas, the six
  values' kinds, the six labels' kinds; the bar, its text, Exit); the alignments read from the
  constructor's `text_item_create` calls (the names, counts, plurals, title and status centred
  (1), the values right (2), the labels left (0)). `hover` the topmost item (the bar's first, the
  items without an id too), `text` by its kind, `hires` a row's area or label of a row ever built
  or the Portal's.
- **The guild** (`town::guild`, `[guild]`): `slots` the part's `guild_slots`, the Library's one
  more, none for a level whose guild building the faction lacks or the map forbids; `Guild::open`
  the scrolls then the spells; a shown slot frame 0 and its spell (70 with the Aurora), an empty
  slot frame 1, **past the slots frame 0** hidden (both items). The hover takes the topmost
  **shown** item (an empty scroll under its hidden spell answers), GENRLTXT 715 **with the
  building's name** (its "%s": the Aurora Borealis', `hall::name` of 26).
- **The still** (`h3-map-client`'s `town_window`, `h3-map-view fort`, `guild`): the situation begun
  by the engine (the town's buildings checked against the kept sets as the hall's), the view's
  counts and Portal and the guild's counts checked against the kept ones; **the guild's spells the
  kept slots'** (the start's draw by the original's generator: the engine's own draws others; its
  counts checked), the treasury the kept part's (the hall's reason). A row's press opens the
  engine's hire (`TownCommand::Recruit` of the row's building, M6's `recruit::open`); a spell's or
  the Aurora's press the message box (the spell's picture captioned with its name, its text the
  `spell-text` family's basic description; left an OK box, right a held one).
- **Found by the first runs:** the guild's slots past their count keep scroll frame 0 (16 stills
  off); the cursor over a box or the hire is the default one (`crdeflt.def` frame 0, the message
  box's `mouse_set_cursor(0, 0)`; the recruit dialog's too), held none (5 stills off); the
  recruit dialog's disabled Recruit carries state 0x20, not 8 (the item check reads both); the
  fort's Exit holds state 14 (disabled) while the hire runs (the executive manager's start, not
  read), drawn as before (the window is not drawn again until the next frame step).
- **Not drawn here:** the creatures' frame clock (T5c2's sequences), the town screen under the
  book's offer (T5c2), play (T5d).

### 7.34 The fort's window and the Mage Guild drawn: the sequences (M7 T5c2, 2026-12-09)

Taken whole by the user (offered cut at the hire against the guild, or in three). Every one of the
twelve T5b sequences is drawn exact (every screen ours writes equal to the original's then, and
every number its timeline holds), no `drawn = false` left; the guild's two book stills too.

- **The model** (`town::sequence`'s `windows` module): a left click on the view's building asks the
  host (`Ask::Fort` for 7 to 9, `Ask::Guild` for 0 to 4, `Ask::Hire` for a dwelling 30 to 43 or a
  horde of the town's creatures) and opens what it gives (`Screen::give_window`, `Given`: the
  fort's rows owned, `FortFacts`, each row's creature's DEF's groups; the guild's slots and spells,
  `GuildFacts`, and the book's offer, `Book`), at once, no fade; the art given at the opening
  (`Opening::windows`, `WindowKit`: none in play until T5d, so a click there keeps play's notice).
  The window takes every input but a hire's: the moves its hover, a click its hover then Exit (the
  window's end) or a press, a **right press its hover then its press** (`fort-right`), Enter and
  Escape Exit pressed and the end at the release; the guild's box over it (an OK box or held)
  takes its own keys and release.
- **The fort's clock** (`fort_dialog_proc`): at its opening the frames' deadline (shared,
  0x698998) 100 ms on; then at each message and each idle millisecond, once the clock passes it,
  the deadline moved on by 100 ms or by the lateness and every row's creature stepped
  (`h3_ui::stats::Steps::step_with`: **one generator for all the rows**, the window's +0x68 to
  +0x84 in order) and the window drawn. The groups drawn are the original's `rand()`'s, whose state
  at the window is the start's draws' (the engine cannot repeat them): a sequence's `generator`
  (ours alone, the harness passes it by) is a state that reproduces its recorded draws, the first
  found by simulating the rows' steps from each state upward (`castle-mixed`'s 203 explains the
  three sequences that draw; `fort-portal` draws none). The rows' `creatures` lines are told only
  while the fort is the topmost (the recording reads them only then): the step of a press's
  message (`fort-hire`'s 600, before the hire's loop) shows at the hire's close.
- **A hire** (`Window::Hire`, the host's M6 recruit dialog, `town_frames::windows::Hire`): over
  the town screen or the fort; its tick moves the shared deadline on as the creature dialog's (its
  cards stepped by the host when it moves, standing at the opening); the default cursor (frame 0)
  where the cursor is drawn; **the parent's Exit disabled while it runs** (state 14, drawn so:
  the fort's by the step of the press's message, the town's by the panel). Its close: over the
  fort the fort again, its hover at the mouse, **a purchase's row count drawn at the next step**
  (`fort-hire`'s 1000 still shows the old count: the window is drawn whole only then), the town's
  facts after it taken under it; over the town the town again, its facts after it, its view drawn,
  its hover at the mouse where it moved, the frame steps due. A town's dialog closes after a
  purchase as the original's (+0x48 98); the engine keeps a town's hire of two creatures open, so
  the host sends its `Close` (MCL-Q308).
- **The guild** (`mage_guild_open`): no clock; the offer before it a question (style 2: Yes and No,
  `Shows::Ask`, GENRLTXT 215 with the spell book's picture, type 8) or an OK box (214); Yes's
  release asks the purchase (`Ask::BuyBook`, the engine's `BuySpellBook`) and opens the guild with
  the facts kept; No and the OK nothing, the town refreshed. A spell's box its description with its
  picture (type 9), the Aurora's GENRLTXT 715 without one; the cursor the box's, then the arrow.
- **A window's end** (`town_screen_refresh`): the town the topmost, the view drawn once, the frame
  steps due run at once (the guild's and the offer's two late ones: they hold no clock), **the
  town's hover at the mouse only after a click** (an Exit click empties the status bar over the
  town's Exit; after Enter none: `fort-portal`'s mouse over a building left it unhovered, the
  opening click's text shown).
- **The facts** in the replay (`town-frames`): the fort's rows the engine's as the stills take them
  (`town_window::fort_rows`, shared), the guild's spells a kept guild still's of the sequence's
  situation and seed (`windows::kept_spells`: the start drew them), the book's offer by the
  engine's hero (its purchase tried on a copy) and the kept gold; a purchase's charge on both bars
  from the kept treasury.
- **The book's two stills** (`h3-map-view guild kept/guild-castle-book*.toml`): `town_open` stops at
  the first frame step and the click asks nothing more, so the still is the town sequence of its
  situation, town and seed replayed with its first click alone at 251 (`town_frames::book_still`),
  drawn with the default cursor at the kept pointer: both exact.
- **Not drawn yet:** play (T5d); the guild's spells learnt at its end (nothing on the screen).

### 7.35 The fort's window and the Mage Guild in play (M7 T5d1, 2026-12-09)

T5d cut by the user at its start: **T5d1** both windows on the town screen in play and the spell
book bought, a hire's click its notice; **T5d2** every hire through M6's recruit dialog over the town
screen and the fort (MCL-Q308's close), its play games.

- **The facts** (`h3_map_view::town::played`): `fort` (the rows by `fort::view_rows`, shared with
  the stills and the replay since T5c1's `town_window::fort_rows` moved there: the counts and the
  Portal the view's, the growths the engine's of the buildings shown, MCL-Q303's inputs none; the
  standing set the title's; the viewer's colour) and `guild` (the slots the engine's `guild::slots`
  of the buildings shown, none for rules without the town part's parameters; the spells the view's
  `TownBuildings::guild`, the engine's own draw: play shows what the engine teaches, where the
  replay keeps the original's; the Aurora the view's). Both read the town as `hall` does (one
  helper, `Viewed`: the town, its buildings shown, its faction's code and record, the engine's town
  of its built and forbidden sets).
- **The book's offer** (`played::book_offer`, `mage_guild_open`'s test as the engine's
  `guild::offers`): to the visitor, else the garrison hero; offered when its details are the
  viewer's and it wears no spell book (a worn artifact of the `spell_book` effect, or a worn
  combination with such a part), the question when the treasury pays the rules' price
  (`spell_book_price`: the original's 500 gold), the poor box below. *Provisional* (the agent's,
  M7's review list): **no offer in an ally's town** (the engine sells an ally's visitor nothing,
  TD-11), as MCL-Q306's hall offers nothing there; the original offers it to the current player.
- **Hosted** (`h3_map_client::town_play`): the windows' art of the town's faction
  (`Halls::windows`: the layout's `[fort]` and `[guild]`, the hall icons, the kingdom bar; given at
  the opening and again at each switch, `Screen::give_windows_kit`); `Ask::Fort` and `Ask::Guild`
  answered from the view (`Given::Fort` with each row's DEF's groups decoded, `Given::Guild` with the
  offer); a fact that does not read leaves the click to the notice. The rows' groups from the
  viewer's own generator seeded by the time at the opening (`Screen::seed`; the original's `rand()`
  is the game's, never the engine's). Drawn by `Kit::compose_window` (the window, the kingdom bar
  from the view's treasury, a box over it), every press over a window taken at its release.
- **The purchase** (`Ask::BuyBook`, the offer's Yes): `TownCommand::BuySpellBook` through the
  session (the engine gives the book, takes the price and teaches the guild's spells at once, E09
  §12: the report tells the hero's spells before and after); the facts after it the view's (both
  bars' treasury) with no change of the screen's (the guild opens with the facts it kept). A
  refusal is told and the guild opens all the same (*provisional*: the offer's own test is the
  engine's, so none is expected).
- **The question's buttons** (play's input): the model takes the offer's keys alone (Enter Yes,
  Escape No, as recorded); a press on its Yes gives Enter, on its No Escape, elsewhere nothing
  (`Kit::popup_button`: the box's own layout), each key's release at the button's release. An OK
  box takes any press as its OK (Enter), as before.
- **A hire's click** (a dwelling's, a horde's, a fort's row's or the Portal's, left or right): its
  notice (`Notice::TownWindow`, `MCL-STUB-7` narrowed to it and the buildings of T6), the input
  dropped; over the fort an OK box over the window, the fort the topmost again at its OK (the
  model's `window_box_gone` names the window it returns to).
- **The map at the close:** nothing new to tell: the close's `TownAfter` gives the resources (the
  book's price spent), the hero's book shows in the status window (its spell points).
- **Played:** `map/games/town-windows.window.txt` (`castle-mixed`: the fort's rows from the view, a
  row's and a dwelling's notice, the guild with the engine's spells, a spell's box) and
  `town-book.window.txt` (`castle-book`: the offer, Yes by its button, the guild with 19 500 gold,
  the map with Orrin's spell points and 19 500 gold); every frame read back exact and every change
  the headless loop's; the seven earlier town games too.
- **Left** (T5d2): the hires (the dwellings', the hordes', the fort's rows', the Portal's) through
  M6's recruit dialog, a town's dialog closed after a purchase (MCL-Q308), the fort's count again
  at its next step, the map at the close (the garrison's and the visitor's armies).

### 7.36 The hires in play (M7 T5d2, 2026-12-09)

Taken whole by the user (offered cut at the town screen's hires against the fort's). Every hire
of the town screen goes through M6's recruit dialog in play: a dwelling's and a horde's from the
screen, a fort's row's (left or right) and the Portal's from the fort's window.

- **The dialog without its session** (`h3_map_client::recruit_play::Recruit`): the recruit dialog
  of M6 T2b holds no session now; each call lends it (`open(&dyn Session, ..)`, `input(&mut dyn
  Session, ..)`), as `hero_play::HeroScreen` does, so the town screen, which holds the session,
  hosts it. The map's `Hosted` is the dialog with its session (its own clock: the cards stepped
  100 ms on); over the town screen the cards step when the screen's shared frames' deadline moves
  (`Recruit::step_at`: the creature dialog's tick, design §7.22, `town-frames`' `Hire::tick`), the
  first telling only kept (the cards stand at the opening). Its draws are the kit's to draw
  (`Recruit::draws`, as the replay's `Hire`), the no-room box and a card's creature dialog among
  them.
- **The way in** (`town_play::Hosted::hire_open`): the model's `Ask::Hire` of the original id (a
  dwelling 30 to 43, a horde, a fort's row's building, the Portal's 22) sends
  `TownCommand::Recruit` of its index in the faction's record through the session; a horde the
  engine refuses would try its creature level's dwelling (the replay's order; the engine took the
  Griffin Bastion itself). The dialog laid out from the view waits for the model's
  `Window::Hire` (the click's or the press's), then is hosted. A refusal or a dialog that does not
  lay out is told in the report and the model's window closed at once (*provisional*: no box), an
  open decision then closed.
- **While it shows:** every window event is the dialog's (its typed digits too: `Dialog::types`),
  the model played to it with the mouse's point alone (its window takes no other); its change
  marks the model's (`window_changed`); the model's own state draws the parent's Exit disabled and
  the default cursor (T5c2); a held creature dialog hides the cursor.
- **A town's dialog after a purchase** (MCL-Q308 (a), now in play too): a taken `Buy` of a town's
  source (`HireSeen::Town`) whose hire the engine keeps open (two creatures) sends its `Close` at
  once; a one-creature source (a dwelling without its upgrade, a horde, the Portal) the engine
  closes itself.
- **Its close** (`hire_closed`): after a purchase over the fort the fort's facts again from the view
  (`played::fort`: the row's count, drawn at the fort's next step by the model), then the town's
  facts after it from the view (the bars, both resource bars' treasury; `give_after`, shared with
  the moves' `sent`), then the model's `window_closed` with the purchase (the fort or the town the
  topmost, the hover at the mouse); without one the model's close alone.
- **The right button** over the fort's window and the guild (`input_of`: `Key::RightButton`'s
  press and release at the mouse the window's events left): a row's press opens its hire as a left
  one (recorded, `fort-right`), a spell's held box; the town screen's held boxes stay out of play
  (*provisional*). `h3play.py`'s `rclick x y` presses the right button.
- **The map at the close:** nothing new: `TownAfter` already tells the heroes' status windows with
  their armies and the towns' garrisons, the resource bar (design §7.24, §7.30).
- **Played:** `map/games/town-hire.window.txt` (`castle-mixed`: the upgraded Guardhouse's hire,
  Max, Recruit, closed after the purchase, 14 Halberdiers in the garrison and 18 950 gold; the Upg.
  Training Grounds' hire closed by Close), `town-fort-hire.window.txt` (`castle-mixed`: the
  Halberdiers' row by the left button, Max, Recruit, the fort's row at 0 and 18 950 gold; by the
  right button, Close), `town-horde.window.txt` (`castle-horde`: the Griffin Bastion's seven
  Griffins), `town-portal.window.txt` (`dungeon-portal`: the Portal's 14 Pikemen, its row at 0);
  `town-windows.window.txt` without its two hire notices (the hires' own games now); every frame
  read back exact and every change the headless loop's, the earlier town games too.

### 7.37 The town-only windows read (M7 T6a1, 2026-12-09)

T6 written in full at its start (T6a the town-only windows, T6b the Thieves' Guild, T6c the town
events' boxes, T6d M6's dialogs hosted; each read, recorded, drawn and played in M7's order);
T6a taken whole by the user for one session (stopped at a seam if it grows). Read whole:
`blacksmith_dialog_create` 0x5D1360 (its items), `blacksmith_dialog_proc` 0x5D1C60,
`blacksmith_dialog_hover` 0x5D1B60 (named), `blacksmith_dialog_right_click` 0x5D1AA0,
`town_blacksmith_buy` 0x5D1D30 again (its boxes); `transformer_dialog_create` 0x5654F0 (its
drawing, E09 T52 read its rules), `transformer_slot_row_create` 0x566760, `transformer_slot_refresh`
0x566030, `transformer_slot_click` 0x566490's views; `town_screen_proc`'s left cases of the
buildings T6a owns; `dialog_def_set_frame` 0x4EAFF0. The rules (the price, the refusals, the
targets, Convert's and Cancel's work) are E09's (`E09-trades.md` §4, §7; E09 design §110, §113).

**The Blacksmith's dialog** (the Blacksmith 16 of any faction, a Stronghold's Ballista Yard 22)

- **The way in** (`town_screen_proc` 0x5D3935 and 0x5D3BB0): `town_blacksmith_buy` with the town's
  visitor and the faction (the Ballista Yard faction 0: the Castle's Ballista). No visitor: GENRLTXT
  274 "Only visiting heroes may use the %s." with the **Blacksmith's** name (`building_names_neutral`
  16, the Ballista Yard's too) in an OK box (style 1, centred, no picture), no dialog. Else the
  dialog built, run modally (`dialog_run_modal`), destroyed; on Buy (0x7802) with a human current
  player the machine given and its gold taken, then TCOMMAND 31 "%s purchased" with the creature's
  singular name in an OK box (style 1, no picture). Either way the town screen's resource bar
  redrawn after (0x5D394F, 0x5D3BBA); nothing else of the screen changes (a machine is no army).
- **The dialog** at (235, 106), 329 × 388, flags 0x12 (a shadow), in the viewing player's colours
  (0x200/0xD to every item): `TPSmith.pcx` the whole; the title GENRLTXT 275 "Build a new %s"
  (the creature's singular name) at (0, 15), the width × 30, `bigfont.fnt` colour 7 centred;
  "Resource cost:" (JKTEXT's last line, `dialog_static_texts_set` kind 25 on item 2) at (0, 210),
  the width × 30, `medfont.fnt` colour 1 centred; the price (the creature's gold cost, decimal) at
  (129, 284), 69 × 17, `smalfont.fnt` colour 1, alignment 5; `resource.def` frame 6 at (147, 244);
  `tpsmitbk.pcx` at (64, 50), 200 × 150, and over it the machine's creature DEF (its record +0xC) at
  the same place, **group 2** from frame 0; `StatBar.pcx` at (8, 363), 312 × 17, and the status
  text over it (`smalfont.fnt` colour 1 centred, empty at first); Buy `iBUY30.def` (42, 312) and
  Cancel `iCancel.def` (224, 312), 64 × 30, Enter and Esc. The machine is
  `blacksmith_machine_creatures` 0x642E90's by faction (the Ballista, the First Aid Tent, the Ammo
  Cart: the engine's `WarMachineSale`).
- **Buy disabled** (0x200/5 with 0x1000) for a current player not human, and when the viewing
  player's gold is below the price or the visitor wears the machine (no message; E09's
  `CannotPay` and `HasWarMachine`).
- **The clock:** the frame deadline now + 100 ms at the opening; at each deadline the machine's
  frame + 1 (modulo the group's count, `dialog_def_set_frame`), the deadline + max(100, the
  lateness), the dialog redrawn. The Ballista's and the Ammo Cart's standing groups hold one frame
  (T6a2: the deadline moves every 100 ms, the frame stays 0, the screen unchanged).
- **The hover** (a mouse move onto another item than +0x60's): over Buy GENRLTXT 596 "Build %s",
  over Cancel 597 "Don't build %s" (the creature's singular name), else the empty text, into the
  status text, its area shown. **The right press** on any item: the machine artifact's description
  (`artifact_description_text` 0x4DB3E0, M6's artifact box's text) held (style 4) at (−1, 28), no
  picture.

**The Skeleton Transformer's dialog** (a Necropolis's 22)

- **The way in** (`town_skeleton_transformer_open` 0x5D2F90, E09 T52): the visitor's army, else the
  upper bar's (the garrison hero's, else the town's); the upper bar's selection (a stack or the
  portrait: §7.84's T6E-1) gives the upper bar's even with a visitor. Run modally; at its end the screen's selections cleared, both
  bars redrawn, `town_screen_refresh`. No hero or owner test.
- **The dialog** at (100, 67), 600 × 485, flags 0x12, `SkTrnBk.pcx` in the viewing player's
  colours; `smalfont.fnt` colour 7 centred GENRLTXT 486 "Holding Area" at (25, 21) and 487
  "Skeleton Transformer" at (320, 21), 257 × 18; `medfont.fnt` colour 7 centred 488 at (25, 55)
  and 489 at (320, 55), 257 × 42 (the left half names the given army's side: the original's
  labels as they are). The slots (`transformer_slot_row_create`): the given army's 0 to 5 at
  (45 + 83c, 109 + 98r), its 6 at (128, 305); the holding army's at (334 + 83c, 109 + 98r) and
  (417, 305). Each slot: the portrait `twcrport.def` (frame the creature + 2) at (X, Y), 58 × 64;
  the selection frame `TwCrPort.def` frame 1 at the same place, hidden; the count (decimal) at
  (X − 5, Y + 68), 66 × 16, `smalfont.fnt` colour 1 centred; an empty slot's portrait and count
  hidden. The buttons (`custom_button_create`): Move all `AltArmy.def` (146, 416), Convert
  `AltSacr.def` (269, 416, disabled at the opening), Cancel `iCancel.def` (392, 416), 64 × 32, no
  hotkey; their hints and right-click texts Help.txt 590 to 592. The status text at (8, 459),
  585 × 19, `smalfont.fnt` centred.
- **The hover:** the base dialog's (`dialog_mouse_move`): the hint of the item under the mouse into
  the status text. A slot's hint: the given side GENRLTXT 482 "Select %s"; the holding side 490
  "The %s will become %s", or 491 / 492 when the creature is its own target (the singular name
  for a count of 1, else the plural; the target's likewise); none for an empty slot.
- **The presses** (`transformer_slot_click`, E09 T52): the right press, or a left press on the
  selected slot, the creature type's dialog (`creature_type_dialog_create` with 119, 32 as the
  hire dialog's cards; recorded centred at (251, 144), 298 × 311, T6a2): held for the right, modal
  for the left; M6's. Nothing selected: the slot
  selected and its frame shown (an empty one too). A slot selected: the same creature merges into
  the pressed slot, a different one (or an empty slot) swaps; the frame hidden, both slots drawn
  again; Convert enabled while a holding stack's target differs from it, Move all while the given
  army has creatures. A button's right press its Help text held.
- **The buttons:** Move all each given slot i into the holding army (at i when empty, else the
  first of the type or the first empty), then drawn; Convert each holding stack to its target (its
  sound: the creature's record's wav, played), its count kept; Cancel every holding stack back (at
  its own index when empty, else the first of the type or the first empty) and the dialog ended.
- **The engine's side** (E09 design §113, decision 229): `TownCommand::Transform { town, army,
  slot }` converts one given stack in place; the holding army is no state of the game. Play maps
  the dialog's work onto it at T6a4 (a holding stack's origin slots, Convert's commands, the
  merges and the re-slotting Cancel makes) and asks where it cannot be the original's.

**The description boxes** (the left press of a building that opens nothing)

- The Silo 15; 17 but the Tower's, the Dungeon's and the Conflux's (the Artifact Merchants, M6's
  market); 21 but the Stronghold's (the Freelancer's Guild, M6's market) and the Conflux's (the
  University, M6's); 22 of the Rampart, the Tower and the Fortress; 23 of the Tower, the Inferno,
  the Dungeon and the Stronghold; the Grail's building 26 (E09 T83's): the right press's
  description box (§7.18) as an **OK box** (style 1; the same title, text, picture and caption).
  The ship 20, 27 to 29, a Conflux's 22 and the other factions' 23: nothing.
- **Keep their notice** (M6's, the epic's M7 decisions): the Tavern 5 and a Castle's 22 (its
  Tavern), the Shipyard 6, the Marketplace 14 and the merchants' 17 and 21, the University; an
  Inferno's Castle Gate 22 (outside M7).

**VCMI 1.7.5 compared** (`CBlacksmithDialog`, `CTransformerWindow`): the Blacksmith's places, the
title, the cost's label and value, the buttons and their hovers agree; VCMI clips the creature to
the background's box. The Transformer's background, labels, slot places and buttons agree;
VCMI moves a whole slot between the two sides by one click (no selection, no merge, no swap) and
trades each moved slot by its index, as our engine's `Transform` does.

**What T6a2 records:** the Blacksmith (a Castle's with and without the gold, with the machine
worn, a Stronghold's both buildings, the no-visitor box; the hover, the right press, Buy's
purchase box, Cancel, the clock over a few frames); the Transformer (a visitor's army and a
garrison's, a selection, a merge, a swap, Move all, Convert, Cancel, the hover, a right press);
the description OK boxes of each faction's buildings above and the Grail's.

### 7.38 The town-only windows recorded (M7 T6a2, 2026-12-09)

In the same session as T6a1 (T6a taken whole). Recorded as town sequences (no stills: the
sequences' frames hold every state the stills would), each twice, the second run `ok`.

- **Harness:** the screen kinds `smith` and `transformer` (`h3adv.SMITH_VTABLE` 0x6438CC,
  `TRANSFORMER_VTABLE` 0x641694); their items over the town screen kept with their DEF frames
  (`service_over_items`: the Transformer's slots' and custom buttons' vtables too) and labelled with
  `h3lod.label`'s `hall = "services"` (the windows' set with TCommand's records, JKTEXT's lines and
  Help.txt's two fields); the Blacksmith's machine apart (`machine`: its item 6's frame), its frame
  deadline waited for as the fort's (`town_overdue`). `test_h3map`'s `ServiceWindows` (three
  tests).
- **Situations:** `castle-smith` (the Blacksmith, the Silo and the Grail's building; a visitor with
  no war machine), `castle-smith-worn` (the visitor wears a Ballista), `stronghold-smith` (the
  Blacksmith and the Ballista Yard), `stronghold-smith-none` (no visitor; the Hall of Valhalla),
  `necropolis-transformer` (the Veil of Darkness and the Transformer; Pikemen in two stacks,
  Walking Dead, Skeletons, a Green Dragon), `necropolis-transformer-garrison` (no visitor; the
  town's Archers and Skeleton Warriors). A visitor's town holds no building whose visit shows a box
  at the opening (a first try with the Hall of Valhalla showed its +1 Attack box at 250 ms).
- **Sequences** (`map/town/sequences.toml`, `drawn = false` until T6a3): `smith-castle` (the
  dialog, Buy's and Cancel's hovers, the machine's none, a right press held, Buy, the purchase's
  box, the resource bar's 17 500), `smith-castle-worn` (Buy disabled, state 12: a click does
  nothing), `smith-stronghold` (the Ballista Yard's Ballista at 2 500, Cancel; the Blacksmith's
  Ammo Cart at 1 000, bought), `smith-stronghold-none` (GENRLTXT 274 naming the Blacksmith),
  `transformer` (a move into the holding area with the selection frame, the hints 482, 490, 492, a
  swap, Convert: the Green Dragon a Bone Dragon, Cancel), `transformer-all` (a right press's
  creature dialog, Move all, Convert's Help 591, Cancel), `transformer-garrison` (the garrison
  given, a swap on the given side), `describe-castle` (the Silo's and the Grail's OK boxes),
  `describe-stronghold` (the Hall of Valhalla's), `describe-necropolis` (the Veil of Darkness's).
- **Settled:** §7.37's reading throughout; the machine's one-frame groups; the creature type's
  dialog centred; the Transformer's items 101 to 142 the slots by side and slot (count, portrait,
  selection frame each: the given army's 0 to 6 then the holding army's), 143 to 145 the buttons,
  146 the status text.

### 7.39 The town-only windows drawn (M7 T6a3, 2026-12-10)

Taken whole by the user (offered cut at the Blacksmith with the boxes against the Transformer).
Every one of T6a2's ten sequences is drawn exact (every screen ours writes the original's, every
number of its timeline), no `drawn = false` of T6a left; the town's other 50 sequences unchanged.

- **The left click's boxes** (`town::describe::left`, `Screen::left_box`): §7.37's buildings that
  open nothing show the right press's description box as an OK box; the Blacksmith (or a
  Stronghold's Ballista Yard) without a visitor GENRLTXT 274 with the Blacksmith's name, centred.
  **No hover at a click's box's close** (recorded: `smith-castle`'s status bar keeps the click's
  text though the mouse moved during the dialog; the describe boxes' hovered building stays −1).
- **The Blacksmith** (`town::smith`, the layout's `[smith]`; the screen's `sequence::services`): a
  click with a visitor asks its facts (`Ask::Smith`, `Given::Smith`: the engine's ruleset's machine,
  `smith::machine`, its standing group's frames, Buy enabled by the engine's purchase tried on a
  copy) and opens it at once over the town screen (`windows::Shown::whole` false: drawn after the
  resource bar, under a box); its clock steps the machine as the fort's its rows (a `machine` line
  per frame moved: none recorded, the groups hold one frame); the hover over the topmost **shown and
  enabled** item (a disabled Buy is not found: `smith-castle-worn`'s status unchanged over it);
  a right press the machine artifact's description held at (−1, 28) (M6's `hero::artifact_text`);
  Cancel's click its end, the town's hover where the mouse moved, **nothing of the screen drawn
  again**; Buy the host's purchase first (`Ask::BuyMachine`, the engine's `BuyWarMachine`), the
  dialog's end, TCOMMAND 31's box centred; the town's resource bar drawn again at that box's close
  (the replay's host). Enter and Escape press Buy and Cancel, acting at the release (not recorded).
  **Only the background takes the viewer's colours** (recorded: the backdrop, the status bar and
  the buttons keep their own, though 0x200/0xD goes to every item).
- **The Skeleton Transformer** (`town::transformer`, `[transformer]`): a click asks its facts for the
  bar it is given (`Ask::Transformer(Bar)`: the visitor's, else the upper bar's, the upper bar's
  with an upper stack selected; `Given::Transformer`: the engine's targets, `transformer::Sale`);
  the given army the screen's own facts'. No clock. The hover's text the hint under the mouse **after
  each move and each click** (a moved stack's hint at once; Move all disabled by its click: the
  empty text). A given empty slot hidden; **a holding slot not drawn again since the opening shows
  its blank portrait** (frame 0) and an empty count, hidden once drawn again empty (Move all draws
  every slot; Convert none of the empty ones: `transformer`'s untouched slots stay blank). A right
  press on a stack (or a left press on the selected one) asks its creature type's dialog
  (`Ask::CreatureType`), the host's (`Window::Held`, `Window::Type`; laid out by
  `creature::open_type` centred at (251, 144), no Dismiss), **the mouse hidden under the held one**,
  no tick; its close the Transformer again. Cancel: the stacks back, the dialog's end, the screen's
  selections cleared, the facts after it taken when the given army changed (the replay's kept live
  part), the view drawn once, the town's hover where the mouse moved.
- **Provisional, not recorded:** the modal creature type's dialog on the selected stack, a right
  press on a button (its Help.txt text held, centred), the Blacksmith's keys.
- **Not drawn here:** play (T6a4: the Blacksmith's and the Transformer's facts through the session,
  the holding area mapped onto `Transform`); the description boxes already show in play (the
  model's; `MCL-STUB-7` narrowed), the two windows keep their notice. `town-frames --engine` refuses
  the Transformer's end without the facts after it until T6a4.

### 7.40 The town-only windows in play (M7 T6a4, 2026-12-10)

Taken whole by the user (offered cut at the Blacksmith against the Transformer). Both windows are
hosted on the town screen in play; the description boxes were already the model's (T6a3).

- **The Blacksmith** (`h3_map_view::town::played::smith`): its facts from the view and the
  ruleset: the machine the building sells (`smith::machine`, as the replay's), Buy enabled when
  the visitor's details are the viewer's, it holds no such machine (worn or in its backpack: the
  engine's `HasWarMachine`) and the treasury pays its price (`CannotPay`); the machine's standing
  group decoded by the client. Buy sends `TownCommand::BuyWarMachine` (the building's index in the
  faction's record, `played::build_index`) through the session; the facts after it the view's,
  kept until the purchase's box closes, when the town's resource bar is drawn again (0x5D394F, as
  the replay's host). *Provisional*: Buy's test duplicated from the engine's on the view, as the
  book's offer (T5d1); an ally's visitor at an own town (never the engine's window hero, E10
  decision 24) not separated.
- **The Skeleton Transformer** (`played::transformer`: the targets the town part's parameters,
  numbered by the battle's tables; the replay's `Engine::transformer` now calls it): its creature
  type's dialog laid out from the view as the creature dialog (`town_play::Bars::child`).
- **The holding area mapped onto `Transform`** (`h3_map_view::town::transformer::Transformer::work`):
  the dialog keeps, per stack, the given slots its creatures came from (a bit each: a merge joins
  them, a swap exchanges them, Move all and Cancel carry them with the stack) and, per given slot,
  how often its creatures became their target (Convert counts each holding stack whose target
  differs; a dragon converted twice is a Bone Dragon, then a Skeleton). At Cancel's click, when
  the given army changed, the model asks the host for the work (`Ask::Transform { bar, steps }`,
  before it plays the click): the engine's commands on the given army, in order:
  1. each given slot transformed in place as often as its creatures were (`Step::Transform`: the
     engine's one-stack `TownCommand::Transform`, `TownArmy::Visitor` or `Garrison` by the bar);
  2. each stack after Cancel gathered at one of its given slots (its own slot after Cancel where
     that is one, else the first) by `Step::Move` of the others onto it (one creature: a merge);
  3. each stack moved to its slot after Cancel, in slot order: `Step::Move` (the army's
     `ArmyCommand::Move`) into an empty slot or swapped with another creature's, `Step::Split`
     (`ArmyCommand::Split`, the target left with the stack's count) exchanging two stacks of one
     creature, which a move would merge.
  The host (`town_play::Bars::transform`) sends them through the session in order (the first
  refusal told, the rest dropped) and gives the facts after them from the view; the model takes
  them at the dialog's end as before (`take_after`). No command when the given army ends as it
  was opened (the model takes no facts then). **The original's army is always reachable** (no
  question opened): the total stack count never grows, so Cancel always finds room; a stack's
  most (`max_stack_count` 1 000 000) bounds no merge a town's armies make; an ally's visitor's own
  army is the engine's to transform (`Access::Visit`). *Provisional* (M7's review list): the work
  sent at Cancel (the original converts at Convert; the holding army is no state of the game, so
  nothing else sees the difference) and the commands' order.
- **The replay** (`town-frames`): its host sends the same commands to its engine game; with
  `--engine` the facts after them are play's (else the kept live part's). `transformer`,
  `transformer-all` and `transformer-garrison` with `--engine`: 26, 18 and 14 screens exact (the
  engine's army after the work the original's). The Blacksmith's four sequences cannot be compared
  so: their visitor carries the game's random starting army (no `map_army`), which no engine's map
  holds (the lower bar differs from the opening on).
- **Played:** `map/games/town-smith.window.txt` (`castle-smith`: the dialog, the machine's held
  description, Buy, the purchase's box, 17 500 gold on the resource bar at its close, the dialog
  again with Buy disabled, Cancel, the Silo's box; 42 of 42 frames read back exact, 43 of 43
  changes the headless loop's) and `town-transformer.window.txt` (`necropolis-transformer`: the
  recorded `transformer`'s work, the dragon's type held, Convert, Cancel through the session
  (`Transform` of slot 3, `Move` 3 to 0); again the two Pikemen exchanged, Cancel (`Split` 4 to 3,
  5); 41 of 41, 43 of 43). `MCL-STUB-7` narrowed: the town screen's notices left are M6's windows
  (the market, the Tavern, the Shipyard, the University), the Thieves' Guild (T6b) and an Inferno's
  Castle Gate.

### 7.41 The Thieves' Guild read (M7 T6b1, 2026-12-10)

T6b written in full at its start (T6b1 read, T6b2 recorded, T6b3 drawn, T6b4 in play; the queue);
T6b1 and T6b2 taken for one session by the user. Read whole: `thieves_guild_new` 0x5C8190 (the
items), `thieves_guild_hint` 0x5C9710, `thieves_guild_proc` 0x5C9930; `thieves_guild_fill`
0x5DDA10's drawing (E09 T32 and T33b read its rules: the rows, the values, the parts; E09-tavern.md
§6, §13), `thieves_guild_rank_sort` 0x5DF160 again; `visit_object`'s case 97 (the Den of Thieves,
0x4AA1CC to 0x4AA27C); the tavern dialog's Thieves' Guild button (0x5D7BE0 to 0x5D7C3C);
`hero_screen_show`'s second argument (0x4E1969). The texts: `dialog_static_texts_set` kind 14
(JKTEXT's records "1st" to "8th", the nine rows' names, "Best Hero", "Personality", "Best
Monster"), GENRLTXT 185 (the skills' four names), ArrayTxt 169 to 172 (the tactics), GENRLTXT 601
(Exit's hint), ADVEVENT 142 (the Den's message).

**The window** (vtable 0x643764, 800 × 600 at (0, 0), modal; built whole, then filled for a level)

- **Static items** (`thieves_guild_new`, every level): `TPRank.pcx` (0, 0, 800, 600) in the viewing
  player's colours (`dialog_picture_player_colours`); the strips `PRStrips.def` frame i at
  (317 + 66 i, 7), 66 × 540, ids 700 + i (i 0 to 6); the columns' pictures `PRRed.pcx` at
  (253 + 66 c, 334), 62 × 109, ids 900 + c (c 0 to 7); the columns' headers (JKTEXT "1st" to
  "8th") at (253 + 66 c, 12), 62 × 30, `bigfont.fnt` colour 7 centred, ids 800 + c; the rows' names
  (JKTEXT, the nine rows in `GuildRow`'s order) at (26, 42 + 32 k), the ninth at (26, 299),
  224 × 30, `medfont.fnt` colour 7 centred, ids 604 to 612; "Best Hero", "Personality" and "Best
  Monster" at (26, 392), (26, 450) and (26, 500), the same size and font, ids 620 to 622;
  `TStatBar.pcx` (9, 556, 734, 18) id 40 and its text id 41 (`smalfont.fnt` colour 1 centred);
  Exit `TPMage1.def` at (747, 556), 48 × 40, id 0x7800, its key Enter. The texts by
  `dialog_static_texts_set` with kind 14; then `thieves_guild_fill` with the level.
- **The players' columns** (the fill): n the players still in the game (game +0x1F636 by colour
  clear; a defeated one is out). The strips 700 + n − 1 and on and the columns' pictures and
  headers from n on are hidden (0x200/6 with 4): n columns, n − 1 strips. **Every row name and the
  three parts' names stay**, whatever the level: a level shows its rows' flags only.
- **A row's flags** (rows below the level's count: 2 at 0 or 1, 4, 6, 8, 9 at 5 or more): the
  players' values sorted by `thieves_guild_rank_sort` (all colour slots, game +0x1F634, in colour
  order; an exchange sort from the highest, a later greater value swapped in); then from the
  first, each run of equal values (players in the game only) a place, its k flags (`itgflags.def`,
  frame the colour, 15 × 20, id −1) at (259 + 66 place + dx, 40 + 32 row + dy) by the run's size
  and the flag's place in it (the fill's two tables, 0x5DDA50 to 0x5DDD52):

  | k | dx | dy |
  |---|---|---|
  | 1 | 18 | 1 |
  | 2 | 12, 24 | 1, 1 |
  | 3 | 6, 18, 30 | 1 each |
  | 4 | 0, 12, 24, 36 | 1 each |
  | 5 | 0, 12, 24, 36, 18 | 1 × 4, 5 |
  | 6 | 0, 12, 24, 36, 18, 30 | 1 × 4, 5, 5 |
  | 7 | 0, 12, 24, 36, 6, 18, 30 | 1 × 4, 5 × 3 |
  | 8 | 0, 12, 24, 36, 6, 18, 30, 42 | 1 × 4, 5 × 4 |

  The order inside a run is the sort's, not the colour order. The sort compares values only, so
  the engine's places (`GuildRanking::places`) and the players' colours rebuild it: a value
  greater than another is a lower place, an equal one the same, a player out of the game the
  lowest (−1); the drawing runs the same exchange sort over those (T6b3; checked by a recording
  with ties).
- **A column's parts** (per player in the game in colour order, column c): the window's +0x60 + 4 c
  the colour; the column's picture becomes `PR<colour>.pcx` (0x68A2D4: Red, Blue, Tan, Green,
  Orange, Purple, Teal, Rose; 0x200/0xB). From level 1 the best hero (E09 §13's rule; none: no
  item, and no level-2 part): its **own** small portrait (the hero table's +0x30 name of the hero's
  portrait +0x34: a hero the map paints shows its own) at (260 + 66 c, 360), 48 × 32, id 750 + c,
  the hero kept in 0x6AA9B8 + 4 c. From level 2 with a best hero: GENRLTXT 185 ("Attack", "Defense",
  "Power", "Know." on four lines) at (258 + 66 c, 396), 53 × 44, `tiny.fnt` colour 1 left, id −1;
  the four skills (+0x476 to +0x479, each clamped to 0–99) in decimal at (258 + 66 c,
  396 + 11 j), 53 × 20, `tiny.fnt` colour 1 right-aligned, ids 1 + c, 10 + c, 20 + c, 30 + c. From
  level 3, every column: the tactic (ArrayTxt 169 + ai_type: Warrior, Builder, Explorer, Human for
  a human, 3) at (251 + 66 c, 452), 66 × 20, `smalfont.fnt` colour 1 centred, id −1. From level 4
  the best creature (none: no item): `twcrport.def` frame creature + 2 at (255 + 66 c, 478),
  58 × 64, id 850 + c; the whole army it was found in (14 dwords: a town's shown army or a hero's)
  copied to 0x6AA660 + 56 c and its slot (the first of the creature's) to 0x6AA634 + 4 c.
- **The resource bar** (found by T6b2's recording, then read: the fill's end, 0x5DEE1B to
  0x5DEE57): a kingdom bar (`resource_bar_create` with 1: `kresbar.pcx` at (7, 575), 738 wide,
  the seven amounts 1001 to 1007, the date 1008) on the window, kept at its +0x80, drawn
  (`resource_bar_redraw`), under the status bar, Exit beside it.
- **The hover** (message 4, an item other than the manager's last: `thieves_guild_hint`): into item
  41, items 40 to 41 drawn and (8, 556, 736, 18) shown: a skill's value its skill's name
  (`primary_skill_names`; formatted with the name as the format, harmless), a best hero its name
  (+0x23: the map's own where it renames), a best creature its plural name (+0x18), Exit GENRLTXT
  601; anything else (a flag, a name, a strip, the background) the empty text.
- **The right press** (0x200/0xE; `thieves_guild_proc`; the left press does nothing but Exit's):
  a skill's value, in **any** column, its description held (`message_box` style 4,
  `primary_skill_descriptions`, no picture); a best hero only in the viewer's own column (the
  column's colour the viewing player): `hero_screen_show` with edx 1 (no Dismiss) and its second
  argument 1, which runs the hero screen **held** (`popup_run_held` until the right button's
  release; the town screen's portraits pass 0, the modal screen); a best creature only in the
  viewer's own column: `creature_dialog` of the copied army and slot, no hero, no town, held at
  (119, 20), no Dismiss. Another player's column opens nothing (its hover names it). E09's survey
  (§13) and the address map said "a click": it is the right press.
- **Opened** from the Den of Thieves (`visit_object` case 97, a human's visit only; the computer's
  sees nothing): the cursor set to the arrow and shown, ADVEVENT 142 in an OK box (style 1, no
  picture), then the window with 99 (every row and part), run modal (`dialog_run_modal`, vtable
  +0x18 with 0), destroyed, `adventure_full_update` (1, 0); no mark, every visit alike. From the
  tavern dialog's button 11 (the town's or the map's Tavern: M6's dialog) with −1, the viewer's
  tavern count (`player_tavern_count`: its towns with a Tavern or Castle's Brotherhood; a map
  Tavern counts nothing), its video paused while it runs (`videos_pause`, `videos_resume`), the
  window kept in 0x6AA62C.
- **Against the engine's view** (`ThievesGuild`, protocol v74 and v92): the level, the rows' places,
  the players shown (the defeated left out: the original's out-of-the-game columns) and each
  one's best hero (its type, its skills from level 2) and best creature (its type, from level 4)
  are there. **Not there:** the best hero's own portrait and name where the map gives them
  (MCL-Q309), and the tactic line (`TWN-STUB-18`; MCL-Q310; both there now: §7.104). The own column's right presses need
  the hero (the viewer's own: found in the view by the same rule) and the army and slot of the
  best creature (the viewer's own: its towns' shown armies, then its heroes', the first stack of
  the creature), both from the viewer's own view.
- **For T6b2:** a Den of Thieves' sequence on the map (the box, the window at 99 with ties and an
  absent colour, the hover over each kind of item, the right presses on a value, the own hero and
  creature and another's, Exit) and the levels 0 to 4 as stills of the window opened from a
  town's Tavern (the tavern dialog is M6's: the stills compare the window alone).

### 7.42 The Thieves' Guild recorded (M7 T6b2, 2026-12-10)

After T6b1 in the same session (T6b1 and T6b2 taken together). The window recorded as stills (the
runbook's "The Thieves' Guild's stills"): its states are still pictures (no step on the clock, no
fade seen), and the Tavern's way in passes M6's tavern dialog, which ours does not draw yet.

- **Harness:** `h3map.py thieves` (`map/town/thieves.toml`): a still opens the window from the Den
  of Thieves (`opens = "den"`: Red's one hero's arrow step onto it, ADVEVENT 142's box closed by
  Enter) or from Red's town's Tavern (`opens = "tavern"`: the town opened as a town still, its
  Tavern clicked where the hover names it, the tavern dialog's button 11); `hovers`, `press`,
  `right`, `press_opens`, `pointer` as the fort's stills; the live part keeps the guild as
  `h3adv.guild_state` reads it (`columns`; `rows` [row, place, colours]; `parts` [colour, hero
  type, skills, tactic's record, creature]), the viewer, the players in the game, the window's
  items with each picture's DEF or PCX name (`[id, state, frame, picture, label, x, y, w, h]`),
  the press's box or dialog (`over`). The window's screen kind is `thieves` now
  (`h3adv.THIEVES_VTABLE`; E09's reads named it `guild`, the kind the Mage Guild's window took at
  T5b); `TOWN_OPENS` takes `tavern`. `test_h3map`'s `ThievesStills` (five tests).
- **Situations** (`map/town/situations/`): `den-four` (Red, Blue, Green, Orange: Tan absent between
  them; towns 1, 1, 2, 1; Green two heroes; Red's hero two artifacts in its backpack; every army in
  the map), `den-eight` (all eight colours alike: a town and one hero of the same army and skills
  each), `thieves-tavern-1` to `-4` (Red with one to four Rampart towns with a Tavern, Blue and
  Green beside it). All with `bonus = "gold"`.
- **Recorded:** eleven stills, each twice: `den-four` (with six hovers: a value, the own and
  Blue's best hero, the own creature, Exit, a flag), `den-four-name` (the pointer on the own best
  hero: its name in the status line), `den-four-skill`, `-hero`, `-creature` (the right presses:
  the description held, the hero screen held over the window, the creature dialog held at
  (119, 20)), `den-four-other` (another player's hero: nothing), `den-eight` (runs of eight on two
  lines, eight columns, seven strips), `tavern-1` to `-4` (levels 1 to 4: 2, 4, 6, 8 rows; the
  hero from 1, the skills from 2, the tactic from 3, the creature from 4).
- **Settled:** §7.41 throughout, but the window's **resource bar** (a kingdom bar the fill builds
  last, under the status bar: read then, §7.41). **The flags' order** is the exchange sort's over
  all eight colour slots: a run's flags drawn in the sort's order, which `guild_state` lists
  reversed (the dialog's items); `den-four`'s towns row (Blue, Red, Orange left to right, Tan
  absent at slot 2) and obelisks row (Red, Blue, Green, Orange) follow from the places alone by
  the sort, as T6b3 will rebuild them. The skill's hover names it by PRISKILL's record; the own
  hero's name and the creature's plural name in the status line stay while a press is held.
  **Not reproducible run to run:** about one new game in ten draws differently in spite of the
  seed (the computers' tactics, every starting bonus, Red's gold): `den-eight`'s second run and
  `tavern-4`'s first came back `CHANGED`; the two runs of three that agree are the still (the
  lane's TRAPS).
- **For T6b3:** the facts from the kept parts (the guild, the viewer, the players, the resource
  bar's amounts and date from the window's items, the tactics' records: MCL-Q310's line as built
  meanwhile is checked against the human's alone); the hero portraits by type (no situation paints
  a hero: MCL-Q309 not exercised); the held hero screen and creature dialog M6's.

### 7.43 The Thieves' Guild drawn (M7 T6b3, 2026-12-10)

Taken whole by the user (offered cut at the right presses: the window and its hover against the
three held overlays). All eleven of T6b2's stills drawn exact (`h3map.py drawn`'s
`thieves-<id>`); every other still, sequence and situation the same.

- **The window** (`town::thieves`, the layout's `[thieves]`): `thieves_guild_new`'s items from the
  layout in its order (the strips' frames 0 to 6, the columns' pictures, headers, the nine rows'
  and three parts' names, the status bar, Exit), the background in the viewer's colours; the
  columns by the players in the game, n − 1 strips, the rest hidden (§7.41). The texts' keys
  `map.town.thieves-*` (JKTEXT 16 to 35 by context, GENRLTXT 185 and 601, ArrayTxt 169 to 172);
  the alignments read from the pushes (headers, names, tactic 1; the skills' names 0, the values
  2). The fill's id −1 items (the flags, a column's skills' names and tactic) under the client's
  own ids 3100 on (`thieves::is_none`), one item to the hover as the original's −1.
- **The flags** (`thieves::flags`): the exchange sort read again (0x5DF160: from each slot, every
  later slot whose value is greater exchanged in) over the eight colour slots valued by the places
  (a lower place the greater, a colour out of the game the lowest), each run of equal places a
  place across, the fill's offsets by the run's size (`runs`); drawn in the sort's order, the item
  order checked against the kept one (the harness lists it reversed).
- **A column's parts** by the level: the hero's small portrait by its type's look (MCL-Q309 (a),
  `thieves::hero_look`: the map's look of the type over the type's own; since E09 T92b MCL-Q309
  (b): the hero's own look by the guild's id where the map gives one), its skills (most 99),
  the tactic line (MCL-Q310 (a): Human for a human, a computer's empty; since T9 the kind the
  engine tells, §7.104), the
  creature (`twcrport.def` frame number + 2); each from its level, the tactic in every column.
- **The hover** (`Thieves::hover`): the kingdom bar's areas first, then the window's shown items;
  a skill's value its name, a best hero its name, a best creature its plural, Exit GENRLTXT 601,
  anything else empty. **A right press's pointer moves with the button held: no hover**, whatever
  the press opened (recorded: `den-four-other` keeps Blue's hero's name with the pointer moved to
  the background; the original's move with a button held is not read: T6b4's to check in play).
- **A right press** (`Thieves::press`): a skill's value in any column its description held
  (`map.hero.box.primary`, a held box centred); the viewer's own best hero its screen held (M6's
  `hero::of` and `layout`, Dismiss disabled as `hero_screen_show`'s edx 1); the own best creature
  its dialog held at (119, 20) (`creature::open` with the new `Whose::CopiedHero` and
  `CopiedGarrison`: the army found by the fill's rule, the towns' shown armies then the heroes',
  no hero, no town, the numbers the creature's own as the group's); another's nothing.
- **The stills' facts** (`h3-map-view thieves`, `thieves_window`): the kept part's guild (the
  places by row and colour, the parts, the level by the rows shown), the resource bar's amounts
  and date from its kept items; the hero screen and the creature dialog from the situation begun
  by the engine, **the hero's experience the kept screen's** (the original's new game draws it:
  70 against the engine's 66; the treasury's case at T5c1). The hero screen's list slots past the
  kingdom's heroes are the original's shown with no picture and not enabled (state 4), M6's
  hidden: neither draws; the comparison passes them.
- **Not drawn here:** play (T6b4: the Den's visit through the engine's events, the facts from the
  view, the presses through M6's hosted screen and dialog, the Tavern's way once M6 hosts it).
  `tavern-4` came back `CHANGED` twice here (the seeded draw: the computers' tactics and Red's
  gold); the kept part stands, ours draws it exact.

### 7.44 The Thieves' Guild in play (M7 T6b4, 2026-12-10)

Taken whole by the user (offered cut: the Den's visit and the window with a skill's description
held against the own column's held hero screen and creature dialog).

- **The Den's visit** (`engine::visits::Told::Thieves`, `visits::thieves`): a visit whose events
  tell a `ThievesGuildSeen` folds the parts after it, up to the next other event, into the guild
  (`ThievesGuild::see`), live or a record's; laid on the Den's tile (the hero enters it), no answer
  kept. Play's find (`paint`): ADVEVENT 142 in an OK box (style 1, no picture: `finds::DEN`, the
  key `map.find.den`), the guild kept on the find (`Found::thieves`), every visit alike.
- **The window asked** (`Loop::thieves_asked`, `reach::ThievesAsked`, `Hosted::thieves`): at the
  Den's box's close, with a host that takes it, the window asked with the guild; the visit's end at
  its close (`Loop::dialog_gone`: the lists and the map drawn whole, `visit_object`'s
  `adventure_full_update(1, 0)`, then the find's rest, as a hero's entry's town screen); a run again
  from a close given at the start asks nothing and ends the visit there; the map runs the tick
  alone under it (`under_dialog`). Without a host that takes it (the record player, a script's
  game) the box's close ends the visit.
- **Hosted** (`h3_map_client::thieves_play::Hosted`, over the map by `dialogs::host`; play's host
  takes it where the town's tables and the army dialog's sources load). **The facts**
  (`thieves_play::facts`): the guild's players by the view's (their colours, in colour order, the
  rows' places by column), each best hero by its type's look (MCL-Q309 (a); since E09 T92b its own
  look by the guild's id, (b)), the tactic line by
  the view's human mark (MCL-Q310 (a); since T9 the guild's kind, §7.104), the best creature's original number (the manifest's keys,
  the battle's tables), the viewer's colour; the kingdom bar's amounts and date the view's
  (`town_play::kingdom_bar`, the town screen's own, factored out). **Input:** the hover
  (`Thieves::hover`); none while the right button is down, whatever its press opened (T6b3's
  finding, now played: the pointer moved with the button held keeps the last text), nor while the
  mouse holds Exit; Exit by the left button's own loop (`h3_ui::input`) or Enter. **A right
  press** held until its release (the cursor hidden meanwhile): a skill's value its description
  (style 4, centred) in any column; the own best hero its screen (M6's `hero::of` and `layout`,
  Dismiss disabled; the viewer's hero of the column's type); the own best creature its dialog at
  (119, 20) (`thieves_play::creature_at`, the fill's rule over the viewer's own armies, moved
  there from `thieves_window`); another player's column nothing.
- **The Tavern's way:** `Hosted::open` takes any guild, so M6's tavern dialog's button 11 opens the
  same window with the session's `GameQuery::ThievesGuild` once it is hosted (`map-client-sub1`'s
  inbox told: a session method asked as the hall's offer). Not built here: nothing calls it yet.
- **Played:** `map/games/town-thieves.window.txt` on `den-four` (the hero's walk onto the Den, the
  box, the window at 99 with four columns, the hovers, the four right presses with a move while
  Blue's hero is held, Exit): 47 of 47 frames read back exact, 48 of 48 changes the headless
  loop's. `h3play.py`'s `rdown` and `rup` hold the right button for a shot. Judgement Day's game
  visits no Den (its records tell no `ThievesGuildSeen`): its window file needs no new Enter.
- *Provisional* (M7's review list): no fade at the window's opening or close (none recorded); no
  button sample (no map dialog plays one); a fact the view does not hold (a player, a hero type's
  portrait, the own hero or creature) closes the window or its press, told in play's report.

### 7.45 The town events' boxes read (M7 T6c1, 2026-12-10)

T6c written in full at its start (T6c1 read, T6c2 recorded, T6c3 drawn, T6c4 in play; the queue);
T6c1 and T6c2 taken for one session by the user. Read whole: `apply_timed_event` 0x4CD710 again
(its box), `town_events_apply` 0x5BFEB0's messages, `town_event_buildings_message` 0x5C0220,
`town_event_creatures_message` 0x5C0400; `message_box_picture` 0x4F4EB0's case for the types 22
to 30 (0x4F4F12); the callers of `map_timed_events` 0x4CD910 and `town_timed_events` 0x4CDA10.
The texts: GENRLTXT 142 (" and "), 587 ("%s has built a %s."), 588 ("%d additional %s available
to recruit in %s").

- **When** (the rule's, E09 survey `E09-construction.md` §8.2): at a player's turn start right
  after the map's timed events (`player_turn_start`, 0x4CC838 then 0x4CC83F: a human's over the
  hot seat's cover, before the start's redraw, as the map's boxes, design §5.31), and on a new
  game's first day in `game_main` after the first `newday.wav` (0x4EFE70, 0x4EFE7B: before
  `turn_timer_start`, so outside the turn's clock). Each fired record of the map's one list in
  order (the towns in the map's object order, each town's events in its file order) gives
  **`apply_timed_event`'s box, then `town_events_apply`'s**; every box only to a human here (the
  player record's two flags, `player_is_human_both` 0x4BAD80) who owns the town, so a computer's
  events show nothing.
- **The message's box** (`apply_timed_event`, the map's timed events' own): per resource 0 to 6
  the amount added, the player's set to 0 when below; the picture's amount the change made (a
  loss at most what was held, so none when the player held none: MCL-Q86's floor is there), a loss
  written as its amount − 100 000 (the caption the amount with its sign, `finds::amount`), a
  picture only for a change not 0, in resource order. Then for a human here the resource bar drawn
  with the new amounts (`resource_bar_update(1, 1)`) and `message_box_pictures` (style 1, OK,
  centred, no timeout) with the event's message (none: the empty text) and those pictures, eight
  a box (never more than seven). **A box always:** `message_box_pictures` shows one with no
  picture, and nothing tests the text, so an event with neither a message nor a change shows an
  empty box (to be seen in T6c2's recording; the map's events' box keeps none for it,
  *provisional*, `paint::event_told`).
- **The buildings' box** (`town_events_apply` with 0x5C0220): each building the event builds, in
  id order, first through `town_build_effects` with the visit (so the garrison hero's and then the
  visitor's visit boxes of a building just built show there, before its box: the Stables'
  GENRLTXT 581, the Mana Vortex's 580, the once-per-hero buildings' 582 to 586, `town::visit`'s;
  the Academy's experience may level a hero up; the Grail's or an upgrade's victory test runs
  too), then as the picture (22 + faction, building) into a list; at the eighth picture the box
  for those eight, and after the loop for the rest. The box's text: GENRLTXT 587 with the town's
  name (its record's +0xC8) and the buildings' names (`town_building_name`: the town's faction's)
  joined by ", " with " and " (GENRLTXT 142) before the last, a name alone without either; the
  pictures `HALL<faction>.def` (`town_hall_icon_defs` 0x67F578) frame the building, its caption
  the name (`message_box_picture`'s types 22 to 30). An event that builds nothing (all standing,
  none of the faction's, a Shipyard without its spot) shows no buildings' box.
- **The creatures' box** (0x5C0400): per level 1 to 7 with a count whose dwelling stands (the
  upgraded one first, as the rule adds them), the picture (21, the creature: the upgraded one where
  its dwelling stood, else the plain one; the count in its high word) into the same list, emptied
  by the buildings' boxes; the box at the end (eight never reached). Its text: GENRLTXT 588 with
  the **first** creature's count, the names and the town's name; the names the first's name alone
  (the creature's singular for a count of 1, else its plural), each later one ", " (" and " before
  the last), its count and a space ("%d "), its name, so "5 additional Pikemen, 1 Archer and 3
  Griffins available to recruit in …" reads count-name for each. The picture `twcrport.def` frame
  creature + 2, its caption the count and the name (`count_name_format`, the type 21's). A level
  whose creatures are lost (no dwelling) has no picture; none added, no box.
- **Order per fired event:** the message's box, the buildings' boxes (with the visits' boxes
  between the builds), the creatures' box; then the next event. The town's map picture (a first
  fort level, a Capitol) changes on the map's object when built (`object_template_redraw`); the
  screen is redrawn whole at the start's redraw after every box (design §5.31), whether it shows
  earlier outside a hot seat's cover is left to T6c3's frames (none of the four recorded builds a
  fort level).
- **The engine's events** (for T6c4): `TownEventFired { player, town, event, text }` after the
  event's `ResourceGained` and `ResourceLost` (the amounts actually given and taken: the
  original's pictures), then each `TownBuilt { event: Some(_) }` with its views and its heroes'
  visits (TWN-STB-001, TWN-ONC-001, TWN-GLD-005: their own events, as a hero's entry's), then the
  creatures' views (TWN-VEW-004): every box's facts are told, the creatures' counts as the event's
  (not the dwellings' totals), which the view takes from the map's event or the changes of the
  dwellings' counts (T6c4 decides with the recordings).
- **For the lane** (its inbox): MCL-Q86's floor read (the box shows the change made, none at 0);
  a map's timed event with neither text nor resources shows an empty box too (`paint::event_told`
  keeps none, *provisional*); both await T6c2's recording of a town event's box (the same code).

### 7.46 The town events' boxes recorded (M7 T6c2, 2026-12-10)

- **The harness** (additive): a situation's town takes `events` (`h3_map_view::situation::
  TownEventSpec`: `message`, optional, `resources`, `players`, `day`, the map's building `bits`,
  `creatures` by level; once, for humans), written as the writer's town of any kind; the runbook's
  "A hot seat" says so. A sequence of `map/sequences.toml` takes `drawn = false` (the town
  sequences' rule: `h3map.py drawn` passes it by) until the viewer draws what it shows (T6c3).
- **Recorded** (`map/sequences.toml`, each twice, the same timeline; the timelines, the samples and
  the live parts kept): `seat-town-event` (a timed event and a town event for Blue on day 1 in a
  hot seat: the map's box, the message box, six buildings, three creatures), `seat-town-many`
  (three events of Blue's in two towns: an empty one, one without text building eleven, one with
  a text adding creatures), `seat-town-start` (Red's day-1 timed and town events at a hot seat's
  start), `turn-town-visit` (a single game's day 2: the event builds the Stables under Red's
  visiting hero).
- **Seen** (as §7.45 read, each box style 1 with its OK, centred, closed at Enter's release with the
  button's sample at its press, the next opening in the release's millisecond):
  - after the map's box the town event's (`seat-town-event` 5 160), its pictures gold 1 000,
    mercury −5, wood **−26** (−30 asked, 26 held: the change made); the buildings' box (576 × 448:
    two rows) names Tavern, Marketplace, Blacksmith, the two dwellings and the upgraded one in id
    order with ", " and " and "; the creatures' "2 Silver Pegasi" (plural), "1 Dwarf" (singular),
    "5 Centaurs" in level order, level 3's lost (no picture), the text GENRLTXT 588 with the
    first's count;
  - **an empty box** (272, 236, 256 × 128: no text, no picture) for an event with neither text nor
    change, whether it adds something or not (`seat-town-many` 4 660 and 5 160);
  - the buildings' boxes **eight, then three** (MG2 supersedes MG1 and the Brotherhood the Tavern:
    eleven of thirteen built), each naming its own (768 × 512, then 576 × 320); then the second
    event's text alone (no picture) and its creatures' box ("4 Pikemen");
  - on the first day after the cover's OK the boxes open at the start's redraw (`seat-town-start`
    4 560: the map's box, the town event's, its buildings'), before the turn's clock;
  - a single game's day 2 (`turn-town-visit` 160, the computer's turn out of sight): the event's
    text alone, the visitor's Stables box (GENRLTXT 581) and then "… has built a Stables." with
    the Stables' picture (`hallcstl.def` 21).
- The live part lists a box's pictures last first (the dialog's items' order; the original's list
  is in resource order, the buildings' by id, the creatures' by level): T6c3's drawing checks the
  places by the frames.

### 7.47 The town events' boxes drawn (M7 T6c3a, 2026-12-11)

T6c3 cut at its start in two by its sequences (the user took it whole, with a stop at the seam
if it grew; it did): **T6c3a** the hot seat's three (`seat-town-event`, `seat-town-many`,
`seat-town-start`), **T6c3b** `turn-town-visit` (a single game's start and the visit's box,
`MCL-STUB-204`). The four re-recorded under Wine for their frames (the timelines as recorded).

- **The facts** (*provisional* where said): the engine's build of the map's towns with events
  (`h3_map_view::town::events::EventTowns`: `h3_map::import`, `h3_towns::town_setup` with any
  seed, the draws none of the events'; the static facts from the engine's ruleset, M7's
  decision), fired at each human's start for the colour's towns in the map's order
  (`EventTowns::fire`): the change made (`change_made`: the sum set to 0 when below), the
  buildings by `h3_towns::event_buildings` as the start found the town, each built in id order
  unless an earlier event of the start built it (`built_with`), the creatures by
  `h3_towns::event_creatures` on the town as built, by the original's numbers. *Provisional*: the
  boat spot not read (an event's Shipyard never built), the Grail's building never forbidden.
- **The boxes** (`town::events::message`, `buildings`, `creatures`): as §7.45 read them; a
  building's picture `finds::picture`'s types 22 to 30 (`[map.finds] halls`, the hall's DEFs;
  `town::hall::name` the caption); the texts the catalogue's `map.town.event.built` (GENRLTXT
  587) and `map.town.event.creatures` (588), the list's ", " and " and " the quests' keys.
  Framed in the colour's colours after the map's timed events' boxes
  (`h3_map_client::paint::Painter::town_boxes`), each with what it adds as it opens.
- **The lists under the cover** (recorded, `seat-town-event` 6 360, `seat-town-many` 5 760 to
  8 100): `covered_view_new_week` draws both lists again after the wait (0x4CA9A4 to 0x4CA9D0)
  but shows nothing; a box's place and its shadow (8 to the right and below, `vShow`) show what
  lies under them as it opens and closes, so a box reaching the lists shows the new player's
  slots there, exactly within its rectangle (`seat-town-many`'s town list shown to x 791 of its
  794). The buildings' boxes are the first wide enough (576 and 768 wide); the map's events' and
  the creatures' boxes reach no list. Ours: `live::Covered::shown`, the rectangle holding every
  event box's so far (each box's place and shadow, `timeline` `hand_events`), the drawn kingdom's
  lists the new player's from the first box on; `panels::shown_lists` and the scene's
  `Draw::Within` (the list items drawn on a copy, only the rectangle kept).
- **The game's first day** (recorded, `seat-town-start` 4 560): the events' boxes open after the
  start's redraw, uncovered (`game_main` 0x4EFE70, 0x4EFE7B after the first `newday.wav`: the
  view, the lists with the hero selected, the minimap), each adding its resources as it opens
  (`timeline`'s `Told::Started`); a later hand-over's over the cover as before (§5.31).
- **Checked:** the three sequences' frames exact (22, 26 and 17), their timelines and samples as
  recorded; `drawn = false` dropped for them, their digests in `timelines/drawn.txt`.

### 7.48 The town events' boxes in a single game drawn (M7 T6c3b, 2026-12-11)

T6c3b taken whole by the user with a stop at its seam (T6c3b1 a single game's start with boxes
before its redraw, T6c3b2 the visit's boxes of a building just built); it did not grow past it.
`turn-town-visit` re-recorded under Wine: the timeline as T6c2's; the live part's random start
bonus another (wood and ore 30 where 20 and mercury 10 where 16), kept, the frames go with it.

- **The facts read under the first box:** the harness reads the live part's `[[turn]]` in End
  Turn's millisecond (160) while the first box waits, before the start's redraw: the turn is Red's
  but its window Blue's (kind 5, crest 1, sand and glass 0, the value the human's, 0) and nothing
  is selected; ours read it as a computer's turn (`turn::walks` failed). Now `turn::before_start`
  (another colour's kind 5 on a turn), `turn::started` (its window the date's at frame 0; its first
  hero, else its first town, selected where none is: *provisional*, as a hot seat's cover's,
  `next_hero_find` not followed) and `turn::before` (the window as its last step drew it: the sand
  and the glass shown, the value a computer's; the facing of the window's colour's first map hero).
- **Seen at 160** (the frames): the screen the computer's start left (`covered_view_redraw`):
  sleep, cast and End Turn drawn disabled (the human start's enabling, 0x4C787C, draws nothing
  before the redraw), the lists as they were (the hero's points bar the old day's, 1 259), no
  selection's frame, no hint; but the minimap drawn over the shield (0x413790 at the human's
  start), the resource bar the new day's (gold 20 500, Day 2: `resource_bar_update` at the box);
  the walk's group 2, frame 0 (the manager's: Blue's hero's standing group, facing 2, from its turn
  out of sight); the box's arrow. Then the event's text (`message_box_pictures`), the visitor's
  Stables box (GENRLTXT 581, `message_box`: its text at x 20 in the original's profile, so laid out
  as `message::told`, not `message::pictures`) and the buildings' box; at the last's close (1 960)
  the start's redraw: the view centred, the hero selected and lifted, its points 1 900 (the
  Stables' 400), the adventure's cursor.
- **Ours:** `NextTurn::before` (`timeline::Before`: the window, the facing, the boxes); the
  adapter's `Painter::single_starts` gives the viewer's uncovered turns the map's timed events' and
  the town events' boxes (a single game shows the map's timed events' boxes too from here on);
  `Loop::before_open` (the four buttons kept disabled and no shield, `Draw::started` and
  `Live::started`; the drawn lists without a selection, the bar and the date the day's; the walk's
  standing group of the facing), `Told::Before` (each box adds its resources as it opens; the first
  none when the facts were read under it, `apply_timed_event` adding them before its box:
  *provisional*, `turn-town-visit`'s adds none), `Loop::before_end` at the last's close (the
  adventure's cursor, `day_start`).
- **The visit's boxes** (`MCL-STUB-204` lifted): `town::visit::of_building` (a building's roles:
  the Vortex's, the Stables', the building visited once's box, `town_visit_buildings`' order);
  `EventTowns::fire` asks `Start::visits` for the boxes the town's heroes take from a building just
  built, before the box its picture goes into (`EventBox::visit`); the adapter gives the colour's
  hero on the town's entrance (the live part's heroes; *provisional*: no garrison hero read in a
  sequence, the heroes' marks and spell points not weighed, the Academy's experience its record's)
  and adds the Stables' points (`visit::stables_points`, TWN-STB-001) to its row of the turn's
  kingdom (`Painter::gained`), which the facts read before the visit.
- **Checked:** `turn-town-visit` exact (15 frames, the timeline's 54 lines); `drawn = false`
  dropped (none is left), its digests in `timelines/drawn.txt`.

### 7.49 The town events' boxes in play (M7 T6c4, 2026-12-14)

T6c4 cut by the agent at its start by game (T6c4a a single game's start, T6c4b a hot seat's cover)
and taken whole by the user; the user agreed that it lifts the lane's `MCL-STUB-8` (the map's
timed events' box at a hot seat's start in play), which it narrows to the game's first day
(MCL-Q311 below).

- **The facts** (play reads no map text or table, M5's rule): the record of a viewer's turn start
  tells every box's facts from protocol v126 on (§7.45's "The engine's events"): each event's
  `ResourceGained` and `ResourceLost` (the amounts given and taken, the change made, so MCL-Q86's
  floor is the engine's), then `TimedEventFired` or `TownEventFired` with its text (the session's
  `texts`), then a town event's `TownBuilt { event: Some(_) }` each with its `TownChanged` and its
  heroes' visits' events (`HeroChanged`, `MovementChanged`; the Stables' `TimedMarkChanged` at the
  command's end, after the creatures), then the creatures' `TownChanged` (TWN-VEW-004: the
  dwellings' counts after them). `h3_map_view::town::fired::of` reads them from the viewer's
  `TurnStarted` to its batch's end on the view before them: the change per event, the town's name
  (`town::played::town_name_of`: its listed record, the client's draw, or the engine's text) and
  faction, each building by its original id with the boxes its town's heroes took from it
  (`visit::boxes` over the events after it to the next building or event, the marks kept for the
  Stables alone, the heroes `town::played::heroes` of the view then), and the creatures as the
  creatures' view's gain by level (the upgraded dwelling's, else the plain one's: the creature
  the original names, `h3_towns::index_creature`; a building's own view is told after it, so the
  one after the buildings' is the creatures'). `engine::played` keeps them by the turn table they
  start (`Played::fired`).
- **The boxes** (`Painter::played_starts`, *provisional* where said): laid out as a recording's,
  a timed event's by `event_told` with the change made, a town event's by
  `town::events::of_fired` (§7.47's `message`, `buildings`, `creatures`, its visits' boxes
  `message_box`'s, §7.48), framed in the viewer's colours, each adding its change as it opens; the
  record's turn holds the treasury after them, so the turn's resources less what they add. A
  single game's (T6c4a) open before its start's redraw (`NextTurn::before`, §7.48's `Before` with
  no window or facing read: the window the turns before left, *provisional*: play's computers'
  turns out of sight draw none); no Stables' points added (the record's turn holds them, the
  drawn lists the day before's until the redraw, as recorded). A hot seat's (T6c4b) go over its
  cover (`Painter::play_seat`: `Cover::events`, the map's timed events' boxes and the town
  events', §5.31); a view whose record holds another human's turn first (MCL-Q97 (b)) shows them
  before its own start's redraw after the replay. The timeline opened a `Before` only after the
  viewer's own End Turn (`Loop::turn_proceed`); after a computer's turn in sight, or the turns a
  replay's cover played, `Loop::ai_end` started the day at once: now it opens them too (found by
  Judgement Day's day 8 in play).
- **The first day** (MCL-Q311, answered (a) by the user 2026-12-14): the game's start tells each
  town event's `TownEventFired` alone (`h3_protocol`'s session `opening`: its text, no change, no
  build, no view of its creatures) and no timed event (the snapshot's `events_today`, with no
  text), so play shows none of the first day's boxes (`MCL-STUB-8`, narrowed: a hot seat's opening
  cover, a single game's first day); the server's and the town lane's inboxes ask for them whole.
- **The harness:** `h3play.py run --humans <colours>` (additive: play's humans, `0` a single game);
  the town set's `castle-events` situation and its two play games, `town-events.window.txt` (a
  single game) and `town-events-seat.window.txt` (a hot seat); `judgement-day.window.txt` closes
  the map's timed events' boxes (Blue's day 1 over its cover, by the Enter that was spare there:
  Blue's first start is told, Red's fires inside the build; Red's and Blue's day 8 after the
  other's moves, an Enter each), its replay the script's (128 commands, the same final hash).

### 7.50 M6's dialogs over the town screen read (M7 T6d1, 2026-12-14)

T6d written in full at its start and cut by the user by phase as T6b and T6c (T6d1 read, T6d2
recorded, T6d3 drawn, T6d4 in play), T6d1 and T6d2 taken for one session. The dialogs are M6's,
read, recorded and drawn there (the hero screen §6.10 to §6.12, its quick view §6.9, the creature
dialog §6.1 and §6.3, its Upgrade E09's survey `E09-hero-buildings.md` §8.3, the level-up dialog
design §5.5); read here is what the town screen does around them. Read: `town_garrison_click`
0x5D4C10's modes 1 and 4 with flag 0 (the town screen) again, `town_screen_proc`'s case for the
bars' items (0x5D4060 to 0x5D41FB, named `town_screen_bars_right`), `creature_dialog` 0x4C6C50's
end and `creature_dialog_proc`'s Upgrade (0x5F4D7F to 0x5F4DFB), `hero_screen_show`'s close
(0x4E1964 to 0x4E1A12), `town_visit_buildings`' Academy (0x5BDC25 to 0x5BDC63) and its callers.

- **The hero screen from a portrait** (mode 4: the selected portrait clicked again, `town_hero_hover`
  0x5C7250's 4; the model's `Ask::Hero`): the hero by the selected portrait's bar (the upper the
  town's garrison hero, the lower its visitor), `hero_screen_show` with `hero_screen_no_dismiss` 1
  (Dismiss disabled: M6's `hero_play::Fixed::no_dismiss`) run modally (no held form), then the
  click's end alone (0x5D4D80: nothing selected, the split mode off, both bars drawn again, Split
  disabled). Unlike the army dialog's portrait (flag 1, 0x5D4EB7) **nothing redraws the town
  screen whole** (no `adventure_full_update`, no `screen_show_rect`): what shows under the closed
  hero screen until the town's next frame step (the window manager's restore of what the 672 × 586
  window at (64, 7) covered, or the screen as the hero screen left it outside the bars) is for
  T6d2 to see. Inside the screen, M6's: its kingdom list (another hero's screen in place), the
  army's moves, splits and the artifacts' (the bars after the close show the changed army), the
  spell book, Quest Log; Exit, Enter or Escape close it.
- **The right presses on the bars** (`town_screen_bars_right`, the right button's flag of the press
  0x200/12 or 14): the upper portrait's frame (123) with a garrison hero and the lower's (125) with
  a visitor hold **the hero quick view at (320, 370)** (`hero_displayed_army` level 2, M6's
  `hero::Quick`, `hero::quick_view`; the hero screen's own at (420, 370)); a slot of either bar
  holding a stack holds **the creature dialog at (119, 20)** with the bar's army, slot, hero and
  **the town** (no Dismiss, no Upgrade: the held one has no buttons; its morale and luck with the
  town: `stack_base_morale` +1 with the Tavern standing and, in a Castle, +2 with the Brotherhood
  of the Sword ever built; `stack_base_luck` +2 in a Rampart with the Fountain of Fortune ever
  built, and the descriptions' lines for them; T3b's `town_morale` gives the garrison's without a
  hero, so a visitor's or a garrison hero's stack is to be compared at T6d3). Every other item of
  the case (the lower portrait 124, an empty slot, a frame without its hero) and the crest (100)
  show nothing; no hover after a right press. No turn test (as the left view's, design-m8 §8.25).
  Ours today: `Screen`'s right press there is unmodelled (`a right press there`).
- **The Upgrade** (mode 1: the selected stack clicked again; `creature_dialog` with the town for
  either bar, `town_screen_view_stack` 0x5D4D47; MCL-STUB-202): offered when the creature is of
  the town's faction and its upgraded dwelling stands (E09 survey §8.2; the elementals not in RoE;
  a creature specialist's own creature with the bar's hero, E09 T62), the button (300 at (75, 237)
  of the dialog) disabled while any resource of `upgrade_cost` (the count × the difference per
  resource, none below 0) exceeds the current player's. Its click asks **GENRLTXT 208** (no format)
  by `message_box` style 2 (Yes 0x7805 and No), centred, with two pictures: gold (type 6) with the
  cost's gold, then the **highest-numbered** rare resource (0 to 5) whose cost is above 0 with its
  amount, none when there is none (so a cost of two rare resources shows one of them; none of the
  base game's upgrades has two). No: the dialog again (0x5F4CFF). Yes: the dialog ends with 300 and
  `creature_dialog` pays the cost from the current player and writes the upgrade into the slot,
  the count kept (0x4C6EDF); then `resource_bar_redraw (1, 1)` and the click's end (the bars drawn
  again: the upgraded creature's portrait). In play the engine's `TownCommand::Upgrade { town,
  army, slot, target }` (TWN-UPG-001, protocol v101) with the target the legal listing names;
  its listing names only an affordable upgrade, so the button's offer when short (shown, disabled)
  needs the offer apart from the listing (the rules' upgrade of the creature and the town's built
  dwellings in the view: T6d3's to settle). On another player's turn the button is disabled
  (`creature_dialog_run` 0x5F4806; M6's `creature::Open::wait`).
- **A visit's level-ups** (MCL-STUB-201): `town_visit_buildings` (the garrison hero's, then the
  visitor's) gives the Academy of Battle Scholars' 1 000 points after its GENRLTXT 584 box by
  `hero_gain_experience` with its levels at once (0x5BDC63): for a human owner here each level's
  dialog (`level_up_dialog` 0x4F8880, at (205, 65), 385 × 470, its offer chosen then OK) over the
  town screen right after the box, before the next box (the Hall of Valhalla's and the Cage's
  follow the Academy's in the code, though no faction has both). The callers: the screen's
  opening (`town_screen_init`, 0x5C65ED and 0x5C661A), a building built with heroes there
  (`town_build_effects` 0x5BF1B1 to 0x5BF1F6: the Academy built with a visitor), a hero hired in
  the Tavern (`town_tavern_click` 0x5D846C: M6's dialog, still a notice) and the Castle Gate's
  arrival (`town_castle_gate` 0x5D8686, 0x5D86B3). A level-up is never on another player's turn
  there (design-m8 §8.25's level-up row: a battle's).
- **On another player's turn** (the lane's inbox, design-m8 §8.25 to §8.28): the hero screen opens
  (mode 4 has no turn test) with its items gated as M8 built (`hero_play::Fixed::waiting`); the
  quick view and the held creature dialog as on the own turn; the creature dialog's Upgrade and
  Dismiss disabled; a window T6d4 adds over the town screen is dropped by a kept message
  (`town_play::Hosted::cancel`, the model's `Screen::cancel`).
- **For T6d2** (the recordings): the hero screen from each portrait and its close (Exit, Escape),
  an army move inside it shown on the bars after; the right presses on both frames, on stacks of
  both bars (a Tavern's and the Brotherhood's morale) and on the items that show nothing; the
  Upgrade's question with gold alone and with a rare resource, its No and its Yes, a disabled
  button; the Academy's level-ups at an opening, the garrison hero's and the visitor's.

### 7.51 M6's dialogs over the town screen recorded (M7 T6d2, 2026-12-14)

After T6d1 in the same session. Two situations (`castle-upgrade`: `castle-bars`' town with the
Tavern, the Brotherhood of the Sword and the dwellings of levels 1 and 7 in both states, its
Pikemen, Angels and Archers, a visitor whose Angels cost more gems than held; `dungeon-levels`:
`dungeon-visit`'s town with a garrison hero and a visitor at level 1, 50 points each) and four
sequences, `drawn = false` until T6d3, each recorded twice with the same timeline. The harness
keeps the hero screen's items by `hero_over_items` (a frame only for a picture's or a button's: the
screen's ids share the town dialog's DEF ids, whose reading took a text's pointer for a frame);
`hero-screen` takes `seed = 1` (its hero's experience is the start's draw):

- **`hero-screen`** (`castle-heroes`): the visitor's portrait selected, clicked again: the hero
  screen at that millisecond (its top `hero`, the box (64, 7) 672 × 586), Dismiss (129) and Split
  (127) disabled, Exit enabled; a stack moved inside (select, then an empty slot); Escape's
  release closes it: **the town screen whole again in that millisecond** (no remnant of the hero
  screen: the window manager restores what it covered), the bars drawn with the move, and **the
  status line the hover's at the click's point** (the portrait's "Select %s (visiting)": the click's
  end and `town_screen_hover` with the click's message, though the mouse moved inside the screen).
  The town's frame steps stop while it shows (the step due at 750 not run) and the overdue step
  runs at the close's millisecond (the next due 150 ms after it, 1 360), as after a held box. The
  garrison hero's likewise, closed by Enter.
- **`hero-right`** (`castle-heroes`): the right press on each portrait holds the hero quick view at
  (320, 370), 194 × 186 (the frames 125 and 123 take the press at the portrait's centre), with the
  hero's own morale and luck (`imrl22`, `ilck22`) and its army packed; on a stack of either bar the
  creature dialog held at (119, 20) with no buttons, its creature at frame 0 (no steps while held),
  its morale and luck with the town (the visitor's Pikemen +3 where the hero's own is +1); on an
  empty slot nothing. Each release: the town again and the overdue step at once.
- **`castle-upgrade`**: the Pikemen's dialog with Upgrade (300) enabled; its click: the question
  (`message_box` style 2, top `message`) at (240, 108), 320 × 384, one picture (gold, 150); No
  (Escape): the dialog again (the creature's steps go on); Upgrade and Yes (Enter): the town at the
  release, the stack upgraded. The Angels' question two pictures (gold 4 000, gems 4); Yes. The
  visitor's Angels: Upgrade disabled (state 0xE: 12 gems against 6 left), its click nothing, Enter
  closes. The crest's right press nothing; the Archers' (no hero) held dialog with the town's morale
  (+3: the Tavern's +1, the Brotherhood's +2).
- **`dungeon-levels`** (`seed = 1`): at the fade in's end the garrison hero's Mana Vortex box
  (240, 204, 320 × 192), then its Academy box (240, 140, 320 × 320; `pskill.def` 4, 1 000), then at
  that box's release its level-up dialog at (205, 65), 385 × 470 (two offers; the left chosen by a
  click, OK by Enter), then the visitor's Academy box and level-up dialog (the Vortex not again),
  then the town screen.

Ours draws none yet: T6d3 (the dialogs laid out over the town screen, the right presses in the
model, the Upgrade's offer and question, the visit's level-ups between its boxes), then T6d4 in
play.

### 7.52 M6's dialogs over the town screen drawn: the hero screen and the right presses (M7 T6d3, part A, 2026-12-14)

T6d3 cut at its start in two parts: part A the hero screen from a portrait and the bars' right
presses (`hero-screen`, `hero-right`: both exact, 26 and 24 screens, `drawn = false` dropped,
their digests in `timelines/drawn.txt`), part B the Upgrade and the visit's level-ups
(`castle-upgrade`, `dungeon-levels`).

- **The model** (`town::sequence`, `bars.rs`): the selected portrait clicked again (mode 4) asks
  `Ask::Hero(bar)` and opens `Window::Hero` (`open_window`, the timeline's `top hero`): the town's
  procedure held as under the other windows, but **no tick and the frames' deadline kept** (the
  recorded `600 due 750` stays to the close; the hero screen moves no `frame_deadline`, unlike the
  creature dialog's idle tick); its close (`window_closed`) the click's end, the facts after it
  when a move was made in it (`took`), the hover at the click's point (the creature dialog's
  case: the portrait's "Select %s (visiting)", the mouse moved in the screen or not) and the
  steps due at once: two at `hero-screen`'s close (750 late by 460 ms, then the close's own: the
  recorded counters +2 and `1210 due 1360`), as after a held box. A right press on the bars
  (`bar_right`, `town_screen_bars_right` 0x5D4060) asks `Ask::Quick(bar)` on a portrait's frame
  (123, 125) with its bar's hero (`Window::Quick`, `top other`) or `Ask::Held((bar, slot))` on a
  slot holding a stack (`Window::Held`, `top creature`: the variant the Transformer's held type
  dialog has, told apart at the close by the Transformer open); an empty slot, a portrait, a frame
  without its hero and the crest nothing (the hover the press ran stays). At a held window's close
  the town again, its steps due at once, **no click's end and no hover** (the press's ran; the
  selection kept, *provisional*: no recording presses with a stack selected). The cursor is hidden
  under both held windows (TRAPS: a held box hides the mouse; `town_screen::Kit::cursor`).
- **The host** (`town_frames`, the new `town_frames/heroes.rs`): the hero screen M6's
  (`crate::hero::Run` over the replay's engine game, Dismiss off: `hero_screen_no_dismiss`, at
  (64, 7)), laid out at the ask and driven by the sequence's inputs (`crate::hero::step_town`: a
  click its move, press and release, a press and a release apart, Enter's and Escape's down and up
  apart: the recorded Exit drawn pressed at Escape's down, 1 200, the close at its release); its
  commands the engine's (`Run::apply`), any one of them making its close take the facts after it
  (without `--engine` the next kept live part, `hero-screen-live-2.toml`; with it play's from the
  engine). The quick view M6's (`hero::quick`, the kingdom list's `quick_of` of a hero by id;
  `hero::quick_view` in the layout's `hero_quick_view` moved to `town_play::QUICK_AT`, (320, 370);
  `town_play::Over::Quick`, closed by the right button's release); the held creature dialog
  `Bars::child`'s, not modal, at (119, 20) with no buttons (`army::Child::Held`), its creature at
  frame 0 (no steps while held: the host gives it no tick). `town_play::Over` is an enum now
  (`Child(Box<army::Child>)`, `Quick`).
- **The creature dialog with the town** (`creature::Whose::InTown(hero, town)`): a hero's stack on
  the bars, left click or right press, shows the hero's numbers with the town's morale and luck
  (`creature_dialog` 0x4C6C50 with the hero and the town): the engine's `stack_morale` of the base
  `hero_facts` sums (the army's `base_morale`, the Alliance's factions joined, the hero's own) with
  the town's siege morale added (`town_bonus`, T3b's `town_morale` with the luck beside it), the
  Spirit of Oppression's cap when worn, the luck `stack_luck` of the hero's own with the town's
  (the Fountain of Fortune's). `hero-right`'s Pikemen +3 (the army's +1, Orrin's Leadership +1,
  the Tavern +1) and Griffins +3, exact. The modal dialog of mode 1 takes it too (play's
  `Bars::child` likewise: T3b showed a hero's stack without the town). *Provisional:* the town's
  luck under the Hourglass of the Evil Hour (the cap zeroes the hero's own) not read.
- **The engine's game of the kept facts** (`heroes::kept_setup`, the replay host only; with
  `--engine` none): `castle-heroes`' engine game holds neither the harness's `army` (the engine
  draws the type's starting army: Orrin's 17 Pikemen and 6 Archers where the recording's hero
  screen shows 10 and 5), nor the walk (Orrin stays off the entrance), nor the garrison hero
  (Edric on the map at (5, 5)), nor the original's drawn experience (70 and 81, `seed = 1`). The
  replay's engine game, begun at the first window's ask (`crate::creature::begin_with`), now gets
  the first kept live part's bars' armies for the heroes of their types and the experience the
  kept timeline's hero screens show at their openings (their item 112, by the name's
  `[HOTRAITS:<type + 2>]`: `kept_experience`), written into the map's setup before the game is
  built (`GameHeroSetup::army`, `HeroDetailsSetup::experience`): the screens' facts and their
  moves then the engine's own. The bars' heroes the asks name are the kept part's by type
  (`heroes::bar_heroes`), not the engine's town's. The other 60 drawn town sequences stay exact and
  the same. *Provisional* (the agent's): kept facts in the engine's setup, as the guild's spells
  and the book's gold are taken from kept parts (§7.34); no new situation, no re-recording.
- **Found against §7.50 and §7.51:** `castle-heroes`' Castle has no Brotherhood of the Sword
  (`standing` 23 is the display piece, as `castle-bars`' town): the held Pikemen's +3 is the
  army's +1, the Leadership's +1 and the Tavern's +1, not the Tavern's and the Brotherhood's; the
  Tavern's and the Brotherhood's together (T6d1's reading: +1 and +2) against the engine's siege
  (TWN-SIE-003: the Brotherhood supersedes the Tavern, +2) is MCL-Q312 (every recording so far
  clamps to +3; settled by part B's `castle-morale`: the siege's, §7.53). The quick view's hero's own morale and luck as §7.51 says (`imrl22` 4, `ilck22`
  3).
- **Play** (T6d4's): play's host still answers `Ask::Hero` with its notice (the click not played)
  and drops the right presses' asks (`Bars::command` none: the press not played); its creature
  dialog of mode 1 shows the town's morale since (`Bars::viewed`).

### 7.53 M6's dialogs over the town screen drawn: the Upgrade and the level-ups (M7 T6d3, part B, 2026-12-14)

Part B of T6d3 (§7.52's cut): `castle-upgrade` (42 screens) and `dungeon-levels` (19) exact,
`drawn = false` dropped, their digests in `timelines/drawn.txt`. Before it `master`'s #1665 (the
town lane's creature counts' storage) was merged into the branch: the 62 drawn town sequences
stayed exact and the same.

- **The Upgrade's offer** (*the agent's call*, settled in the client; no engine query, no contract
  change): the engine's legal listing names an affordable upgrade alone, so the offer is read
  apart from it by the engine's own town rule over the view: `creature::upgrade` takes the town's
  ever-built set the view shows (`TownBuildingsView::built`, the owner's) into
  `h3_towns::town_upgrades` (TWN-UPG-001: the faction's base creature of a level whose upgraded
  dwelling was ever built), the price by `h3_towns::upgrade_price` (the difference times the
  count), enabled while the treasury holds every amount (state 14 else: the visitor's six Angels'
  12 gems against 6), the command `TownCommand::Upgrade { town, army, slot, target }` with the
  bar's army (the upper bar's `Garrison`, the lower's `Visitor`). Offered on the modal dialog
  alone (the held one has no buttons). A specialist's own creature (Gelu's, Dracon's) is not the
  town's (`TWN-STUB-23`, the engine's too). The treasury is the replay host's kept one (the
  purchases' charges on it, as the hire's); play passes none, so no Upgrade (`MCL-STUB-202`, now
  marked at play's call, T6d4's).
- **The question** (`creature::upgrade_question`, key `stats.upgrade`, GENRLTXT 208):
  `message::told` style 2 centred, over the pictures `Upgrade::pictures` names (gold's with the
  price's gold, then the highest-numbered other resource above 0): T6d1's order confirmed by the
  pixels (the Angels' box at 1500: gold 4 000 left, gems 4 right; the box at (240, 108), 320 ×
  384 both times). `creature::Open::offer` keeps the question and the command: the Upgrade's
  click asks it over the dialog, its No (Escape) takes it away, its Yes (Enter) closes the dialog
  with the Upgrade's id (`Answer::Closed(UPGRADE)`, the original's 300), on which the host sends
  `Open::offered` (`town_play::Over::step_child`: `Done::Command`). The replay host pays the
  engine's difference on the kept treasury and draws the resource bar again before the click's
  end (`resource_bar_redraw`); the facts after it the next kept live part.
- **Found, the model** (`town::sequence`): the dialog's idle tick waits while its question shows
  (the box's own loop: no `due` at 800, the overdue tick at the No's 810: `Screen::window_asks`
  holds it, its close runs it); the question's close (No, or the Yes closing the dialog) restores
  the cursor it found (`message_box`'s: the Angels' dialog set none, the frame 1 the Pikemen's
  left back at 1610); the dialog's own cursor change (`Screen::window_cursor`, `mouse_set_cursor`)
  keeps the cursor where the poll drew it (the disabled Upgrade clicked at 2100: the frame 0 at
  the stack's point, moved by the poll at 2112), unlike a box's.
- **Found, the host** (`town_frames`): the creature dialog's creature steps at each of its ticks
  (`dialog_creature_step` 0x4EB060; `h3_ui::stats::Steps` from the game's generator, the hire's
  way): the Pikemen two steps on at 810, under the question too; T3b's `castle-dismiss` closed
  before the first tick, so none showed (play's dialog over the town screen does not step yet,
  T6d4's). And a disabled Upgrade stays on the screen after the dialog's close, to the town's next
  frame step (recorded at 2210, gone at 2300; *provisional* reading: `creature_dialog` disables it
  before the dialog shows, so its draw is in the screen the dialog saved under it and restores;
  none where the close runs a step): the host keeps the button's draw (`town_frames::remnant`).
  The Dismiss and Upgrade disabled on another player's turn (`creature_dialog_run` 0x5F4806) are
  not recorded: whether they leave the same is T6d4's to see.
- **The level-ups** (the model): the visit's steps are `Visit::Box` or `Visit::LevelUp`
  (`Screen::visit`); a level-up's dialog opens at the close of the box before it
  (`Window::LevelUp`, `top level_up`, the cursor the adventure arrow the box's close set: the
  dialog sets none), holds the town's procedure with no tick, follows the mouse (its poll's
  cursor); at its close (`window_closed`) the visit's next step at once, else the town again and
  its steps due (two at 1510), no click's end and no hover.
- **The level-ups** (the replay host, `town_frames/levels.rs`): a sequence's `visit` lists
  `{ kind = "level", hero, level }` after its Academy box (the hero by type as the kept parts name
  it, its new level: ours' facts, as `points`); the dialog M5's (`levels::dialog` at (205, 65), in
  Red's colours, the hero's name by type, its class by the type's place in `hero_type`'s order,
  its large portrait the type's), its primary skill and offers **the kept timeline's dialogs in
  order** (`kept_levels`: item 2004's `[PRISKILL:p]`, the captions 2007 and 2008's
  `[SKILLLEV:l] [SSTRAITS:s]`; *provisional*, the agent's: the original's draws at `seed = 1`
  taken from the recording as part A's experience, confined to the replay host; the engine is not
  asked: its game holds no garrison hero, the harness's write); driven as M5's map loop's box: a
  press on an offer's picture or frame its choice, Enter or Escape its OK, the OK's release its
  close. Without `--engine` alone; with it the engine's boxes and no level-up (T6d4's).
- **The opening's mouse:** the model's pointer at the opening is now the timeline's recorded
  cursor at the load (the harness's park, `232 470` in all 64 timelines), not the first kept
  part's: `dungeon-levels`' only part is kept at 1510, after its clicks (the 62 others the same
  either way).
- **MCL-Q312 settled by recording** (the user's answer, 2026-12-14: record it in the session):
  `castle-morale` (a new situation and sequence: `castle-upgrade`'s Castle with the Tavern and
  the Brotherhood of the Sword alone, no hero, its garrison of three factions, the army's own
  morale −1, below the clamp) holds the creature dialog on two of its stacks: the original draws
  +1 (`imrl42.def` frame 4), the Brotherhood superseding the Tavern (+2, the engine's siege,
  TWN-SIE-003), not T6d1's sum (+3, +2 shown). Ours draws it exact (13 screens): no engine
  change; the kept part's `standing` holds no Tavern beside the Brotherhood (*a reading* of why
  `stack_base_morale` adds one of them).
- **Play** (T6d4's): unchanged in behaviour. Its creature dialog over the town screen offers no
  Upgrade (`Bars::child` given no treasury, `MCL-STUB-202`); the opening's level-ups still close
  with the engine's default (`MCL-STUB-201`); the shared model changes (the tick held under a
  question, the cursor restored at its close and kept at the dialog's own change) apply to its
  Dismiss's question too.

### 7.54 M6's dialogs over the town screen in play: the bars' dialogs (M7 T6d4, part a, 2026-12-15)

T6d4 taken whole by the user and cut by the session at its start (a stop at the seam if it grew):
part a (this) the bars' dialogs in play's host, part b the visit's level-ups (`MCL-STUB-201`).
Play's host (`town_play::Hosted`) now does what the model and the replay host do since T6d3
(§7.52, §7.53); the model (`h3-map-view`) is unchanged.

- **The hero screen from a portrait** (`Ask::Hero(bar)`, its notice gone): M6's
  `hero_play::HeroScreen` of the bar's hero laid out from the session's view (`Hosted::hero_open`;
  `hero_play::Fixed { no_dismiss: true, waiting, .. }`, the archives the kit's, the window's keys
  `town_play::Fixed::keys`, new, given by play) and kept for the model's `Window::Hero`. Every input
  is its own until it closes (`hero_input`: the model given the mouse's point alone, its procedure
  held and its frames' deadline kept), its pass the host's (`tick`: the spell book's facts asked
  again), drawn over the town composed whole (`draw`); its cursor, boxes, held artifact, typing and
  wait its own (the `Dialog` methods delegate to it). At its close (`hero_closed`), after a move
  made in it (`HeroScreen::moved`, new: a management command or the held artifact's give-back), the
  facts after it from the view (`give_after`: the bars with the move), then
  `window_closed(at, took)`: the click's end, the hover at the click's point ("Select Orrin
  (visiting)", §7.51's), the frame steps due; the town composed whole at the close's millisecond
  (no redraw of the original's own). Its moves are the session's and reach the map at the town
  screen's close (`Closing::after`, unchanged). Inside, M6's: the kingdom list, the army's moves
  and splits, the artifacts, the Spell Book through the session, Quest Log.
- **The right presses** (`input_of`): the right button on the town screen is taken when its ask is
  `Ask::Quick` or `Ask::Held` (the town screen's other held boxes still not taken in play,
  *provisional* as before; taken since T8, R4-4: §7.58): the quick view by `Bars::quick` at `QUICK_AT` (`Over::Quick`), the
  stack's creature dialog with the town by `Bars::child` (`Child::Held`: no buttons, the town's
  morale and luck); each closed by the right button's release, no command. The window laid out
  for an ask (`Hosted::pending`) is an `Over` now.
- **The Upgrade** (`MCL-STUB-202` lifted: its markers and its block in `docs/stubs.toml` gone):
  `Bars::child` is given the viewer's treasury from the view (`kingdom_bar`'s amounts, wood to
  gold), so the modal creature dialog offers its Upgrade where the town upgrades the stack,
  enabled when affordable, else disabled; its question's Yes closes the dialog with
  `TownCommand::Upgrade`, sent through the session (`Hosted::sent`), the facts after it the view's
  (the bars and the resource bar's treasury), then the model's close.
- **The creature's steps** (`creature_steps`, `step_creature`, moved from `town_frames` into
  `town_play`; both hosts call them): laid out at the dialog's opening from the model's generator
  and frames' deadline; `Hosted::creature_stepped` steps the creature each time the deadline moved
  (its idle tick; none while its question shows, the model holding the tick), the screen drawn
  again (`window_changed`).
- **The remnant** (`remnant`, moved likewise): at the creature dialog's close a disabled button's
  draw is kept (`Hosted::remains`) and composed while no window shows, until the frames' deadline
  moves (the town's next step), none where the close runs a step (the replay's). *Provisional*
  (the agent's, as the brief asked): on another player's turn the Dismiss disabled there stays the
  same way (`remnant` takes any disabled Upgrade or Dismiss; on the own turn a Dismiss is never
  disabled, so the replay's 65 sequences are the same). Not recorded: whether
  `creature_dialog_run` 0x5F4806 disables them before the dialog's first draw (then they are in
  the screen it saved, as the Upgrade's) wants a recording on another player's turn.
- **Another player's turn** (the inbox's entry of 2026-12-11): the hero screen opens (mode 4 has no
  turn test) gated as M8 built it (`hero_play::Fixed::waiting`, §8.26); the quick view and the held
  dialog as on the own turn; the creature dialog's Upgrade and Dismiss disabled (`open.wait()`, as
  before). A kept message: the hero screen's own pass closes it first (`HeroScreen::tick`, its
  memories kept by the session), then the town screen's pass ends the screen with `cancel`, which
  drops every window part a adds (the hero screen and the one pending, the creature's steps, the
  remnant).
- **The play game** (`clients/map/games/town-dialogs.window.txt` on `castle-upgrade`; `castle-heroes`'
  garrison hero is the harness's write, so the upper portrait's screen is not played): the visitor's
  hero screen (Dismiss disabled) with its Pikemen moved from slot 1 to 3 and its Escape, both right
  presses, the Pikemen's and the Angels' Upgrades with Yes, the visitor's Angels' disabled one, the
  map after Exit; 15 shots, play's own checks: read back 41 of 41 frames exact, afresh 50 of 50,
  headless 43 of 43. Against the recordings (`hero-screen`, `hero-right`, `castle-upgrade`): the hero
  screen at (64, 7), 672 × 586, the bars with the move after Escape and the status line the
  portrait's; the quick view at (320, 370), 194 × 186, the army packed; the held Archers at
  (119, 20), no buttons; the Pikemen's question at (240, 108), 320 × 384, gold 150, then the
  Halberdiers and 19 850 gold; the Angels' question gold 4 000 left and gems 4 right, then the
  Archangels, 6 gems, 15 850 gold; the visitor's Angels' Upgrade disabled (12 gems against 6); the
  status lines at each close the model's (exact in the replay). Where play's facts differ: the engine's start (Orrin's
  experience 65 where the original's new game drew 70 at `seed = 1`: the TRAPS' "A window the
  replay lays out from its engine game shows the engine's start"). Not seen in a shot: the remnant
  (gone at the town's next step, within 150 ms of the close; `h3play.py`'s key holds 300 ms) and
  the creature's steps (the unit test has both).
- **Found:** a unit test's map with a town needs the game's object templates (`MapFile::new`'s
  writer has none: "no template of faction 0"), and a test's `Hosted` holds the session for its
  life (TRAPS: the kept message made due before it opens, the window opened by inputs alone).
  And for part b: play's `Hosted::play` lays out every model window but the hire and the hero
  screen from `pending`, closing one without it at once; a visit's `Window::LevelUp` (never opened
  in play yet: play's visit gives the model boxes alone) needs its own arm there.
- **Tests:** `play::tests::play_s_town_screen_hosts_the_bars_dialogs` (installation-gated, as the
  spell book's): the hero screen opened, a move and its close; both right presses; the Pikemen's
  Upgrade taken (150 gold), the creature stepped at its tick; the visitor's Angels' remnant gone at
  the next step; on another player's turn the Archers' disabled Dismiss's remnant, the hero screen
  opened, and closed with the screen by a kept turn. The drawn town sequences: 65 exact before and
  after, the same digests.

### 7.55 M6's dialogs over the town screen in play: the visit's level-ups (M7 T6d4, part b, 2026-12-15)

Part b of T6d4 (§7.54's cut), by a worker agent after part a in the same session:
`MCL-STUB-201` lifted (its markers and its block in `docs/stubs.toml` gone). Play's host
(`town_play::Hosted`) shows a visit's level-ups over the town screen from the engine's decisions,
as the model (`Visit::LevelUp`, `Window::LevelUp`) and the replay host have since T6d3 (§7.53);
the model is unchanged.

- **The visit's steps from the engine** (`town_play::levels`, new; `Hosted::open` now takes the
  events of the visit's command, an `Open`'s or a hero's entry's walk's, in place of the boxes):
  `visiting` gives each hero's boxes (`visit::boxes` for that hero alone: the garrison hero's, then
  the visitor's, `town_visit_buildings`' order) and right after them a `Visit::LevelUp` for each
  level the events tell of it (`levels_of`: a `LevelUpOpened`, the engine's open decision with two
  offers, or a `LevelGained`, a level the engine gave at once with one offer or none), laid out by
  `h3_map_view::engine::told_level` (new: one event as `played`'s fold lays it out, with the view
  after the command). The report names the boxes and the level-ups (hero, level).
- **The dialog** (`levels::Shown`, moved from the replay's `town_frames/levels.rs`, now in the
  owner's colours; `Shown::lay` for play): M5's dialog at (205, 65), 385 × 470, its hero's name
  (play's own by type, else the map's, else the type's), class (the rules') and large portrait
  (the view's look, else the type's). Laid out when the model opens its window
  (`Hosted::level_open`: none left or one that does not lay out closes the window at once,
  told); every input its own while it shows (`Hosted::level_input`; the model given the input for
  the mouse's point; the presses taken as they come, as a window's): a press on an offer's picture
  or frame its choice, Enter, Escape or a click on OK its close once one is chosen (the OK
  disabled before). The town composed under it (`compose_shown`). Its OK of a decision's level
  answers it through the session (`Answer::LevelUp` with the offer chosen: `Shown::offer`); the
  answer's events give the hero's next levels (`levels_of` with the answered level left out),
  shown at once, else the model's close: the visit's next box or level-up, else the town.
- **The callers in play:**
  - *The opening* (`TownCommand::Open` from the town list or the map): hosted. Before part b its
    level-up stayed open through the whole screen, so the engine refused the screen's town
    commands and bars' moves (`DecisionOpen`, a reading of `check_ready` and `check_managing`)
    until the close's default.
  - *A hero's entry* (`TownOpened::Entered`): hosted. **Found** (a reading of the map's loop):
    the find's `levels` are laid out (`paint::record_finds`) but never due on the map after the
    screen's close (`Loop::gain` takes them only with the experience the find's gain holds, and a
    town's notice holds none), so the stub's "on the map after its close" never showed: before
    part b the entry's level-up decision stayed open after the screen (no `close_levels` for an
    entry). Now answered over the screen; the map shows none after the close (the play game's
    `entry-back`, `entry-back-later`). No change to the map's loop, so `judgement-day` not run.
  - *An Academy built with a visitor* (`town_build_effects` 0x5BF1B1 to 0x5BF1F6): play's build
    show runs no visit (none of its boxes, the model's build show has no visit steps), so its
    level-ups are not shown: **`MCL-STUB-205`** (new): the engine's build visits the building (its
    boxes and level-ups), the town screen shows none, and the open level-up refuses the screen's
    later town commands and bars' moves (`check_ready`, `check_managing`: `DecisionOpen`) until
    the close's `close_levels`.
  - *The Castle Gate's arrival*: not hosted in play (an Inferno's Castle Gate keeps its notice,
    `MCL-STUB-7`), so no arrival's visit.
  - *The Tavern's hire*: M6's notice, out of scope.
- **`close_levels` kept** (*the agent's call*): at every close of a screen opened on the own turn
  (an `Open`'s and an entry's alike now) and where the screen did not open (both error arms, new):
  the engine's default for a level-up nothing hosts (a build's, `MCL-STUB-205`; a screen that did
  not open; a level the screen could not lay out). The play games run answered nothing there (no
  "the engine's default" line). **On another player's turn** no level-up: no visit (no `Open`,
  no events), and `close_levels` not called (as before).
- **The replay host with `--engine`** (`town-frames dungeon-levels --engine`): the engine game's
  level-ups laid out from its decisions too (`levels::visiting` from the opening's events, the
  answer applied to its game, `Engine::answer_level`). Its game holds no garrison hero (the
  harness's write), so its visit is the visitor's alone (Vortex, Academy, one level-up), the
  recording's second Academy box and level-up are not there and the timeline is not the recorded
  one from 1010 (the recorded Enter at 1210 then closes the town screen): as before part b, the
  sequence is not comparable with `--engine`. Without it (`drawn`) unchanged, the recording's
  offers.
- *Provisional* (the agent's): the hero's next level after an answer shown at once with the
  model's window kept (no `top town` between two dialogs; the pixels the same, the original's
  `hero_gain_experience` loop not read for the redraw between); a level given at once shows its
  offer's level as the view after the command holds it (`told_level` with that view, not folded
  event by event). Neither met in a run (1 000 points from level 1 give one level, two offers);
  `levels_of` is unit-tested with such events.
- **The play game** (`clients/map/games/town-levels.window.txt` on a new play situation,
  `map/town/situations/levels-play.toml`: two Dungeons with every building, a hero at level 1
  with 50 points on Fenhollow's entrance and one below Deepmere's; `dungeon-levels`' garrison hero
  is the harness's write): Deepmere's hero's entry (no `Open`): the Vortex box, the Academy box
  (1 000), the level-up dialog with its OK disabled, Enter nothing, the left offer chosen, Enter:
  taken, the town, Escape: the map with no level-up two seconds on; Fenhollow opened from the
  town list: its visitor's boxes, the dialog, the right offer, Enter, Exit. 14 shots; play's own
  checks: read back 88 of 88 frames exact, afresh 111 of 111, headless 90 of 90. Against the
  recorded `dungeon-levels` (its exact replay's frames): the same order (Vortex, Academy, the
  level-up right after, then the town), the boxes' places and the dialog at (205, 65) in Red's
  colours, the OK disabled until a choice, the chosen offer's frame. Where play's facts differ:
  the engine's level draws (faithful: the heroes' level seeds), not the original's new game's at
  `seed = 1` (Valeska: Attack +1, Advanced Leadership or Basic Resistance where the recording's
  Defense +1, Advanced Leadership or Basic Diplomacy; Orrin: Defense +1, Advanced Leadership or
  Basic Water Magic where Basic Eagle Eye); one hero a town here (the recording's both in one).
- **Tests:** `play::tests::play_s_town_screen_hosts_the_visit_s_level_ups` (installation-gated, on
  `dungeon-levels`' map: the `Open`'s decision, `levels_of` with an answer's events, the dialog
  after the boxes, Enter refused before a choice, the right offer and Enter: answered, the hero at
  level 2, no decision left); `h3-map-view`'s `a_record_s_visits_and_level_ups` extended
  (`told_level`). The play games `town-visit`, `town-events`, `town-dialogs` again: every frame
  read back exact, afresh and as the headless loop's. The drawn town sequences: 65 exact before and
  after, the same digests.

### 7.56 The town screen's facts asked and the switch's learning (the inbox's E09 T90 read-in, 2026-12-15)

The town lane's E09 T90a and T90b (protocol v139; E09 design §168.1 to §168.4) read into play by a
worker of the sub-lane before T7 (the user's choice), with MCL-Q308's dead `Close` dropped; MCL-Q300,
-Q303, -Q304 and -Q308 answered (`docs/lanes/map-client/QUESTIONS-ANSWERED.md`). No engine or
protocol change.

- **The query** (`window::Session::town_screen`, beside `offer`; play's `Viewed` asks
  `GameQuery::TownScreen` without waiting, `HotSeat::ask`: the in-process host at once, a server's
  later): `Option<TownScreen>` (none for a town neither the viewer's nor its hero's visit of an
  ally's). A query, so asked on another player's turn too.
- **When asked** (`crate::town_play`): the opened town's after its `Open` (`window.rs`, before
  its facts are built: a hot seat's answer is in the load's facts; a hero's entry's and another
  player's turn's after no command); the new town's at each switch; the shown town's after each
  command the screen sends, its facts then built with the answers (`Hosted::facts_now`, every
  place the facts after a command were built: `sent` (the bars' moves, the Upgrade), the hall's
  Build, the book's purchase, the Blacksmith's, the Transformer's work, a hire's close after a
  purchase, a portrait's hero screen's moves). The answers ride in the facts
  (`town_play::Facts::screens`, `town_play::Sources::screens`, `played::Sources::screens`). Not
  asked: the Castle Gate's arrival (still `MCL-STUB-7`'s notice). A changed answer is told in the
  report (`town <id>'s screen: ship …, growth […]`).
- **A server's answer later** (*provisional*, the agent's; the brief's suggestion): the facts keep
  the last answer meanwhile (none at the opening: no ship, the growths without the map's inputs, as
  before), the town is awaited and asked again at each pass (`Hosted::poll_screen`); once its
  answer came and changed, the facts again from the view with it (the panel's picture and list as
  the load drew them, `TownShown::keep_panel`), the town shown renewed with them when it is the
  answer's (`Screen::renew`, new in the model: as a build's `take_built`, the view's pieces kept
  with their counters and shown by the new standing set, the click map the new one's; the ship
  drawn from the next frame step). Not during a switch (its load gives the new town) nor while a
  purchase's facts wait for its box's close (`bar_after_box`): asked again after them.
- **The facts** (`h3_map_view::town::played`): **the ship** (20) standing, never built, when the
  answer's `ship` is set (the original's `town_ship_update` 0x5BF210 at each `town_screen_load`,
  §7.1): the screen draws its piece and its outline's hover as any piece; **each cell's week** the
  answer's `growth[index]` (the panel's cells, the growth box's total); **the growth box's parts**
  (`town::growth::Growth::with_map`): the Statue's line (the base and the castle's) × `share_bp`
  ÷ 10 000, the Legion's `legion[level − 1]` (the line's level from 1), the owner's dwellings'
  `dwellings[index]`, the Grail's the rest (`growth::text` unchanged: its order is the engine's,
  TWN-GRO-001); the fort's rows' growths the answer's (`fort::told`, `fort::view_rows` given the
  answer). Without one as before (the engine's `h3_towns::growth` with none of the map's inputs).
  `stub: MCL-Q303` lifted in `played.rs` and `fort.rs`. *Not read:* whether the original draws the
  ship right after a Shipyard's build with a boat already on the spot (`town_build_effects`); play's
  facts after a Build carry the answer asked after it, and `take_built` shows the pieces by them
  (*provisional*; no situation has a boat at a Shipyard not built).
- **The switch** (MCL-Q304, E09 decision 328; `Hosted::switched`): `TownCommand::Switch { town }`
  through `Session::town` for the new town at each switch (a list slot, Up, Down), before the
  target's facts are given; with a visitor there the visitor, then the garrison hero, learn the
  guild's spells (the engine's; nothing the town screen shows). Never on another player's turn
  (`Fixed::waiting`: no command there); a refusal told in the report. The target's facts are built
  from the view at the switch with its answer (before: the opening's facts of that town).
- **The replay host** (`town_frames`): the engine game's own answers for Red's towns
  (`Engine::screens`: `h3_game::town_screen` on the wire, `h3_protocol::map::game::town_screen`) in
  every facts it builds (`--engine`) and in the fort's window's rows (`Engine::fort`, both modes:
  the windows' facts are the engine's); at each switch the engine game plays Red's `Switch` too
  (its game sends the opening's `Open`; *the agent's call*), a refusal noted. The recordings'
  facts (`drawn`) unchanged.
- **MCL-Q308** (E09 T87: the engine closes a town's hire after any purchase): the client's `Close`
  after a town's purchase dropped from `recruit_play::Recruit::play` and
  `town_frames::windows::answered` (their `town` flags and the replay's `windows::close` gone); the
  dialog closes with the engine's decision (`recruit::Open::after`'s `After::Closed`).
- **Tests:** `h3-map-view`: `tests/town_played.rs`'s
  `the_town_screens_answer_the_ship_the_cells_and_the_growth_boxes_parts` (the ship among the
  standing set, never built, none for an answer without it; the cells' weeks; each part of the box;
  the fort's rows with and without an answer), `growth::tests::the_town_screens_answer_gives_the_statues_and_the_legions_lines`
  (every line of the box against the engine's sum), `sequence::tests::a_late_answers_town_renewed_its_pieces_kept_shown_by_the_new_standing_set`;
  `h3-map-client`: `play::tests::play_s_town_screen_asks_its_facts_and_sends_the_switch`
  (installation-gated, on the new play situation `map/town/situations/ship-play.toml`: Ashford's
  facts with the answer hold the recorded `castle-ship` still's standing set exactly, the ship among
  it, none without; Down's `Switch` taken, the new town's answer told, the visitor's spells grown; on
  another player's turn no `Switch`).
- **Measured** (2026-12-15): the drawn town sequences 65 exact, the same digests;
  `played_town_sequences` 41 of 65 exact, line for line as the branch's base's (54ebd1b, built
  apart): the 24 others taken for the known kinds (the harness's written heroes, the status line,
  the hall's opening, `dungeon-levels`' visit, §7.55) with no list of the expected failures; a
  failed sequence prints none of its facts' notes, so the compared facts' growths, parts and
  standing sets were seen equal to the kept parts' only in the sequences that reached their notes
  (M7's closure found `town-hire-horde`'s and `hall-build-horde`'s failures to be a standing set
  differing, R4-1, fixed by `played::standing`: both then reach their frames and differ only in
  the resource bar's amounts, the harness's written treasury; no recorded sequence has a ship;
  `castle-ship` is a still, matched by the play
  test); play's 21 town games (the new
  `clients/map/games/town-ship.window.txt`: Ashford's screen with the ship, Down's
  `Switch { town: 1 }` and its answer, Exit) every frame read back exact, afresh and as the
  headless loop's; `clients/scripts/check.sh` whole (coverage: 0 missed regions, lines and
  functions); the scoped verify.
- **Gated** (M7's closure, T8, R4-2 and R4-3): with `--engine` the hall's, the fort's, the guild's
  book offer and the Blacksmith's facts are play's own (`played::hall` with the engine's
  `TownOffer`, `fort`, `book_offer`, `smith` on Red's view; the guild's spells the kept, the
  engine's draw not the original's) and the resource bars the view's treasury; a fact differing
  from the kept part's fails the sequence (not the status bar's text, a switch's list top, nor the
  creatures and the pond of a part kept before T2c2b), its notes told on a failure too; each
  sequence known not to be the original's names why (`sequences.toml`'s `engine`:
  `h3map.TOWN_ENGINE_REASONS`), and the run fails on any other outcome. Measured: 41 exact, 26
  expected (12 the harness's written heroes, 4 its written treasury, 7 the visitor's random
  starting army, 4 MCL-Q38's list order, 2 MCL-STUB-207's build visit; three with two), none
  unexpected; `hall-build-vortex`, `hall-build-horde` now differ over the hall too (its kingdom
  bar), `guild-book-poor` at its timeline (the engine's gold offers the book). Since T8's R4-4
  42 exact: `upgrade-panel-right`, recorded on `castle-upgrade` (no written hero), compares play's
  growth box (`GameQuery::TownScreen`'s, `Growth::with_map`), the hall's and the fort's icons' boxes
  with the original's (`castle-panel-right` cannot: `castle-heroes`' heroes are the harness's).

### 7.57 A whole hot-seat game through the town screen, headless by a script (M7 T7a, 2026-12-15)

T7 cut by the user at its start as M5's T7 (`docs/lanes/map-client/QUEUE-ARCHIVE.md`): T7a the game
headless by `h3_map_client::script` (M5 T7a's, design §5.38), T7b the same game in play's window
by hand; the build's visit (`MCL-STUB-205`, §7.55) its own task after T7b. No library code: a
situation, a script and a test.

- **The map** (`map/town/situations/game-play.toml`, written by `h3-map-view situation`): two
  humans, each with a town whose screen has work every day: Red's Castle Ravensford (a Fort, the
  Tavern, the Blacksmith, the Mage Guild's first level, the Guardhouse) and Castle Thornwick (a
  village: the switch), Blue's Necropolis Gloomhallow (the same with the Skeleton Transformer and
  the Cursed Temple). Red's Knight starts on Ravensford's entrance with no spell book and 990
  points (a battle's level-up), Blue's Death Knight on Gloomhallow's with living Pikemen (the
  Transformer); a Den of Thieves (the guild's window from the map: the Tavern's way is M6's) and
  a savage stack of Pikemen that never flees, out of both players' first sight; a town event of
  each owner's on days 3 and 4 (after the first day: `MCL-STUB-8`).
- **The game** (`clients/map/games/town-game.txt`, to day 8, the user's choice): each line the
  command the window's town screen gives (T7b plays the same lines by mouse and keys): `town
  open` the town list's slot or a click on the town (a hero's entry opens the screen with no
  command), `town switch` the screen's list, `town build` the hall's Build, `town recruit` and its
  `answer hire buy` a dwelling's or the fort's row's hire (the dialog closed by the purchase,
  MCL-Q308), `town book`, `town machine`, `town transform`, `town upgrade` the windows' and the
  creature dialog's, `town heroes` the bars' portraits, `army move` and `army split` the bars'
  stacks. No command for a notice (the market, the Tavern, the Shipyard, the University) or a
  query (the hall's offer, the fort, the guild's window, the Thieves' Guild).
- **What it keeps away** (until its task): a build with a hero in its town where the building is
  visited (the Stables, the Mana Vortex, a building visited once, a Mage Guild's level:
  `MCL-STUB-205`); the Castle Gate (`MCL-STUB-7`); a town event on the first day (`MCL-STUB-8`).
- **Facts of the engine that shaped it:** a command's building is the faction record's index
  (`h3_towns::BuildingId`: Castle's Citadel 7, Guardhouse 22; Necropolis' Citadel 8, Cursed
  Temple 23), not the original's number; a new game's treasury is the difficulty's (20 000 gold,
  20 wood and ore here), the situation's `resources` written only into the original's memory
  by the harness; a walk reaches only tiles its player has seen (an unseen object two walks).
- **Checked by the test** (`script::tests`, no installation needed but for the drawing check):
  every line accepted, each seat's view the engine's `observe` after every line but while a
  battle is held (the battle client's seat's then), the replay verified and pinned (100 commands,
  day 8, 0xdbe31e594afbc0f8: T7b's window replay must equal it byte for byte), both records read
  by the record player's reader, the views' pictures as told and, on the installation, drawn as
  on the file. A change of the engine's rules or of play's input that moves the hash runs the
  window file again (as Judgement Day's).

### 7.58 The town game by hand in the window (M7 T7b, 2026-12-15)

T7a's game (§7.57) played by mouse and keys in play's window (`h3play.py`, M5 T7b's way, design
§5.39), kept whole by the user: `clients/map/games/town-game.window.txt` on `game-play`'s map.
Its replay and both records are the script's byte for byte, every view's frames read back exact
and every change the headless loop's; `script::tests`' pinned hash is therefore the window
game's too (a move of it runs the window file again, as Judgement Day's).

- **Each command's way** (the header's points): `town open` the map's town list (two clicks,
  one when the town is already chosen); `town switch` the screen's own list; `town build` the
  hall's slot, then Build; `town recruit` and `answer hire buy` a dwelling's click or the fort's
  row (day 3's Archers), the dialog's Max for the whole offer or the slider's right arrow a
  creature each, Recruit; `town book` the guild's question's Yes; `town machine` the
  Blacksmith's Buy; `town transform` the Transformer's two slots and Convert; `town upgrade` a
  bar's stack's creature dialog, Upgrade and its question; `town heroes` the bars' portraits;
  `army move` and `army split` the bars' slots and the split dialog; `to` two clicks (the
  minimap's first when the tile is past the view); `auto` the battle panel's Auto Combat;
  `answer level-up first` the first offer and Enter. The market's, the Tavern's, the
  Shipyard's and the University's notices are not opened (no command either way).
- **What opens without a command** (E24 M7 T8, R4-4): on Red's day 8, after the hires, each held
  by a right press, shot, released: the upgraded Guardhouse's popup (Halberdiers, 13 available,
  75 gold), the Blacksmith's description box, the first cell's growth box (Weekly Halberdier
  growth is 21, Basic growth 14, Citadel +7), the hall's icon's box (the City Hall's), the
  fort's (the Citadel's), the resource bar's wood amount (its help), the screen's list's second
  slot (Thornwick's quick view); then the visitor's portrait clicked twice (Orrin's hero screen,
  Dismiss disabled), Escape. On day 9, after the build, the Stables clicked (a building that
  opens nothing: its description in an OK box), Enter. Play took none of the right presses until
  then (`input_of` passed the bars' alone): since T8 it passes every right press the screen holds
  a box of its own for (`Screen::right_own`: the view, the hall's and the fort's icons, the list's
  slots and arrows, the resource bar, a cell or its text, with nothing over the screen; the
  model's other right presses, Exit's or the name's, are still not modelled), and the release
  while a held box shows. The replay and both records stayed the script's byte for byte; every
  view's frames read back exact (17 views, 1 364 frames).
- **The pointer over the hero list** (fixed here): the hover's facts list the viewer's heroes in
  the panels' order (the view's hero list, GAM-HER-003; at a new game their types'), so the
  status bar names the slot's drawn hero after a town's heroes' moves reorder the engine's list.

### 7.59 A build's visit recorded and drawn (M7 T7c1, 2026-12-15)

T7c, cut by the user at its start: **T7c1** (here) the original recorded, the model's build show
running the build's visit, the replay host giving it, drawn exact; **T7c2** play's host
(`town_play`: the engine's events of the build, `MCL-STUB-205`'s lift).

- **Recorded** (two situations and sequences new, each twice under Wine, the second run `ok`):
  `hall-build-scholars` (`dungeon-levels`' Dungeon without the Mana Vortex and the Academy, the
  map's bits 18 and 20, so the opening shows no visit; its garrison hero and its visitor at level
  1 with 50 points; `seed = 1`; the hall's building, the Academy's slot, Build at 900, each box's
  Enter, each level-up's left offer and Enter; 3 700 ms, 38 screens) and `hall-build-stables`
  (`castle-visit`'s Castle without the Stables, bit 20, its garrison hero written, its visitor on
  the entrance from the start; Build at 900, two Enters; 3 100 ms, 31 screens).
- **What the original shows** (`town_build_effects` inside `town_screen_show_build`, §7.25's
  step 2):
  - at Build's millisecond the hall gone and the screen as the show's first draw left it (the
    pieces two steps on: the hall's end's refresh and the first draw; the building not shown
    yet), the resource bar paid, the status bar the hall's building's text (the click's at 400,
    "Capitol"), and the visit's first box over it at once (`top message`, the box's cursor at
    Build's point);
  - the garrison hero's box, its level-up dialog at the box's close, then the visitor's box and
    level-up, as the opening's (§7.53): GENRLTXT 584 with 1 000 points each, the offers
    `dungeon-levels`' at the same seed (`secskill.def`'s frames 15 and 22 for Valeska,
    36 and 22 for Orrin). The Stables
    give the garrison hero its box (581) too, then the visitor's: two boxes alike, the second
    shown at the first's close;
  - nothing drawn under them (no frame step, the counters as at Build's);
  - at the last close (the second level-up's OK at 2010; the second Stables box's at 1410) the
    town the topmost, the pieces' shown flags by the new standing set (the `shown` line there, not
    at Build's), the show's second draw (the counters one on), the dissolve's first step 66 ms
    later; the dissolve, the flash and the restore as without a visit, counted from that close
    (scholars: the flash at 2538, the restore at 3238; stables: 1938, 2638);
  - after a box the arrow back at the mouse (`cursor 1 0`), after a level-up as its dialog left
    it; **no hover** at the close nor at the show's end: the status bar keeps "Capitol" where the
    mouse rests over the visitor's portrait (Build's point, stables) or the garrison's second slot
    (the offer's click, scholars), while `hall-build`'s show without a visit ends with one
    (GENRLTXT 508 at 2128).
- **The model** (`town::sequence`): `Screen::build_visit` (new) takes the host's steps for the
  next build, given with the facts after it in its answer to `Ask::Build` (`Visit::Box`,
  `Visit::LevelUp`, as the opening's `visit`). Build's click closes the hall, draws (the first
  draw) and takes the facts after the build from the queue (refused there without them, as
  before); with steps it shows them over the first draw by the opening's machinery (`hide`'s and
  `window_closed`'s `visit_next`), the show waiting (`hall::Built`: the show, the building, the
  facts after); at the last step's close `visit_next` begins it (`Screen::begin_show`: the facts
  taken, the Dungeon's Vortex's counter, the second draw, the dissolve from that millisecond).
  Without steps the show at Build's millisecond as before. *Provisional* (the agent's reading):
  the visit's boxes and dialogs take the mouse's messages, so the show's end runs no hover where
  the mouse stayed or moved under them (the town's last hover point the mouse's at the visit's
  end); a move during the show itself still hovers at its end, as without a visit (no recording
  moves the mouse during a show).
- **The replay** (`town-frames`): a sequence's `build_visit` (new key, `visit`'s entries) given
  at `Ask::Build` without `--engine`, its level-ups' offers the kept timeline's dialogs after the
  opening's (`kept_levels`, in order); with `--engine` none (its engine game holds no garrison
  hero). The facts after a build keep the bars shown before it (`TownShown::keep_bars`, new,
  *provisional*: a build moves no hero and no creature; the engine game's town holds no garrison
  hero, the harness's write, so its facts showed an empty garrison after the show); with
  `--engine` play's. `h3map.py` takes the key (`TOWN_SEQUENCE_KEYS`).
- **Drawn:** `hall-build-scholars` 38 screens exact, `hall-build-stables` 31, their digests in
  `timelines/drawn.txt`; the 65 other drawn town sequences exact and the same.
- **Play** unchanged: its host gives no build visit, so its show begins at Build's millisecond
  as before (`MCL-STUB-205`, T7c2's).

### 7.60 A build's visit in play and the town game's day 9 (M7 T7c2 and T7c3, 2026-12-15)

T7c's last two parts, kept together by the user at their start; `MCL-STUB-205` lifted (its marker
and its block in `docs/stubs.toml` gone). Play's host (`town_play::Hosted`) gives the model the
build's visit as the replay host has since T7c1 (§7.59); the model is unchanged.

- **The visit from the engine** (`Hosted::build`): after `TownCommand::Build` is taken, the
  events of the command (`Session::last_events`) give the visit as an opening's do (§7.55,
  `levels::visiting`): the boxes and level-ups of the town's garrison hero, then its visitor
  (`Bars::of` the view after the build: a build moves no hero), each hero's level-ups right after
  its boxes; the level-ups queued for `level_open`, the steps given to the model
  (`Screen::build_visit`) with the facts after the build, before the model plays Build's click
  (the host answers first). Without heroes or a visited building no steps: the show at Build's
  millisecond as before. The report names the build's visit's boxes and level-ups (hero, level).
- **The order is the engine's** (*verified*, a reading): the engine visits the garrison hero
  first, then the visitor (`h3_game::town::buildings::by_both`, `town_build_effects` 0x5BF1B1),
  each hero's level-up decision pushed in that order, and an answer answers the player's first
  open decision (GAM-DEC-001): the dialogs come in that order, so each OK answers its own hero's.
- **`close_levels` kept** at the screen's close (§7.55): now only for a level-up the screen could
  not lay out; the play games ran none there.
- **On another player's turn** no build (its Build disabled since M8's T5b2c3b), so no visit.
  A server's seat (`Session::last_events` none: each source but play's hot seat) shows no visit
  and leaves the decision to the close's default, as the opening's there (unchanged).
- **The play game** (`clients/map/games/town-build-visit.window.txt` on a new play situation,
  `map/town/situations/build-visit-play.toml`: `hall-build-scholars`' Dungeon without the Vortex
  and the Academy, a hero at level 1 with 50 points on the entrance and one below it; the
  garrison hero is the harness's write alone, so the game puts the first into the garrison by the
  bars, then walks the second in): Fenhollow opened from the list (no visit), the visitor into the
  garrison, Exit; the second hero chosen (the hero list's first row: a garrison hero is not
  listed) and walked onto the entrance (the screen, no visit); the hall, the Academy's slot,
  Build: the garrison hero's Academy box (1 000), its level-up (the left offer, Enter), the
  visitor's box and level-up (the right offer, Enter), then the show and the town; Exit. Play's
  own checks: read back 90 of 90 frames exact, afresh 112 of 112, headless 93 of 93; the replay
  `answer level-up first` then `second`, no engine's default. Against the recorded
  `hall-build-scholars`: the same order (each hero's box, its level-up right after, the garrison
  hero's first), the box over the show's first draw with the resource bar paid and the status
  bar the hall building's text ("Capitol"), the dialogs at (205, 65); the level draws the
  engine's (faithful: the heroes' level seeds), as §7.55's.
- **The town game's day 9** (T7c3; the user at its start: Red's day 9 appended, days 1 to 8
  kept): Blue's End Turn on day 8, then Red's day 9: Ravensford opened (the Knight its visitor
  since day 8, no garrison hero), the Stables built (the hall's slot (303, 280),
  `hall-build-stables`' point): the Knight's Stables box (GENRLTXT 581) over the show's first draw,
  Enter, the show. **Found:** Red had no wood left on day 9 (20 at the start, 5 from its day-3
  town event, five builds of 5 each), so the Stables' 10 wood were refused (`CannotPay`); *the
  session's call* (no script line of days 1 to 8 changed): Red's day-3 town event gives 15 wood
  in `game-play.toml` (was 5), Red's 10 wood left for day 9. The script's report `99 lines: 101
  commands accepted, 0 refused, 1 battles; day 9`; its replay 103 commands, final hash
  0x706739a290168ae9 (`script::tests::the_town_game_plays_to_day_9…`, renamed). The window file
  (`town-game.window.txt`) run again whole with the day appended: its replay and both records the
  script's byte for byte, every view's frames exact (17 views: 51 counts, read back, afresh and
  headless), the build's visit's line `[Stables]`, no engine's default.
- **Tests:** `play::tests::play_s_town_screen_hosts_a_build_s_visit` (installation-gated, on
  `build-visit-play`'s map: the `Open`, `TownHeroChange::Enter`, the second hero's walk, the
  `Open` again; the hall's clicks and Build: both boxes and level-ups named, the garrison hero's
  first, each answered with its offer, both heroes at level 2, no decision left);
  `script::tests`' town game pinned to day 9. The play games `town-build`, `town-fort` (builds
  without a visit) and `town-levels` (the opening's and an entry's level-ups) again: every frame
  read back exact, afresh and as the headless loop's.

### 7.61 A specialist's Upgrade on the town's bars (the inbox's E09 T92d read-in, 2026-12-16)

The town lane lifted `TWN-STUB-23` (E09 T92d): a stack of a town's garrison hero or visitor whose
specialty upgrades its creature (HER-ADV-010: Gelu's Archers, Marksmen, Wood Elves and Grand Elves
into Sharpshooters; Dracon's Monks, Zealots, Mages and Arch Mages into Enchanters) may name the
specialty's target in `TownCommand::Upgrade`, whatever the town's faction and dwellings; the
original's town screen passes the row's hero to `creature_dialog` (0x4C6D5B to 0x4C6DEB) and offers
the specialty's target in place of the town's (survey `E09-hero-buildings.md` §8.2 point 4).

- **Built:** `creature::upgrade` (§7.53's offer) asks `h3_towns::upgrade_targets` with the row's
  hero (`Whose::InTown`; the town's own garrison none) and offers its first, the specialty's, where
  it is `Some`, else the town's; the price, the enabled state and the command as before. The hero's
  details are made from the view's `HeroInfo` (its type, its level and experience where given, the
  rest empty: `h3_heroes::upgrade_specialty` reads the type's specialty alone), *the agent's call*;
  a hero the view does not list is offered the town's.
- **Not recorded:** no recording of a specialist's Upgrade (its box, question and pictures are the
  town's Upgrade's, §7.51 to §7.53, with the specialty's creature and price).
- **Test:** `town_played`'s `a_specialists_stack_is_offered_its_specialtys_target` (Gelu's
  Archers in a Castle with and without the Marksmen's dwelling, his Marksmen, his Sharpshooters
  and Pikemen, another hero's Archers, a hero the view does not list).

### 7.62 M7's closure: the review and its fixes (M7 T8, 2026-12-16)

Four fresh reviewers read M7's code at 0692fda, one area each (R1 the screen's model, R2 the
windows' model, R3 play's host, R4 the replay, the harness, the data and the games): 25 findings,
15 of them bugs; six fixers took them one at a time. Their notes and reports are on
`map-client/e24-m7-t8-review` (`docs/lanes/map-client/review-m7/`, not for merging). What changed,
by section (each amended where it applies):

- **The screen** (§7.16, §7.19): no switch while a list arrow is held or a window, the fort, the
  guild, the Blacksmith or the Transformer, is open (a switch could start that the model never
  ended, or send `Switch` and queue facts no switch took); the held arrow drops the keys; a
  switch's load clears the selection and the selected portrait (`town_screen_load` 0x5C6D17 to
  0x5C6D35), the split mode kept (no write there); the mouse's moves before the busy cursor's end
  and during a switch move the pointer alone; Split's click by its drawing's own-bar test.
- **The hall** (§7.28): the building's dialog's Enter and Escape (Build and Cancel at the key's
  release), a slot's popup held by the right button (*provisional*: not recorded); a building's
  window's notice by the model's own kind of refusal, never during a build's show or a switch; the
  kingdom bar's boxes `MCL-STUB-206`.
- **Play's facts** (§7.56): a dwelling beside its base horde stands, as the original's (the packs'
  base hordes supersede their dwellings; the town lane asked, its inbox 2026-12-16), its hire
  through the horde of its line and step; the Blacksmith, the Transformer, the Portal, the
  dwellings and the Silo by the faction record's roles, the fort by the view; an ally's hero on an
  own town's entrance is the visitor (§7.30's owner tests), the book's buyer the engine's (none
  offered for an ally's hero: the view gives no details); after a build the panel's picture and
  list stay the load's until the next load (*provisional*).
- **The host** (§7.54, §7.58): a refused `BuyWarMachine` drops Buy's click (no "purchased" box);
  the book's question acts on a release over the pressed button alone; the garrison hero's hero
  screen and quick view open from the upper portrait (M6's `hero::of`, `hero::quick` take an own
  garrison hero, its list frame on row 0; none since T9, §7.97); the screen's own right presses are
  passed in play (`Screen::right_own`: a building's description or a dwelling's popup, the
  icons', the list's quick view, the resource bar's, a cell's growth box), where only the bars'
  were.
- **The replay and the harness:** `--engine` builds the hall's, the fort's, the guild's and the
  Blacksmith's facts and the resource bars with play's own functions on the engine's view; the
  replay's hall and Build on the treasury as the screen shows it; `played_town_sequences` gated by
  each sequence's `engine` reason in `sequences.toml` (42 exact, 26 expected, 0 unexpected; the
  notes on a failure too); the replay's missing build's visit `MCL-STUB-207`; a new recording,
  `upgrade-panel-right` (`castle-upgrade`: no written heroes), so that play's growth box is
  compared with the original's.
- **Tests:** play's host over a session whose town screen's facts and hall's offer come late and
  whose management refuses (`play::tests::town`); the town game by hand opens each right press's
  box, the hero screen and a building's description, no command added (replay and records byte
  for byte the script's, 0x706739a290168ae9).
- **M7's review list:** items for T3a2, T3b1, T6a3, T6c3a, T6c3b, T6c4, T7c1 and T8's own calls;
  T4c1's, T5d2's and T6d's corrected.


### 7.63 The hand test of kit `m7a` and its fixes (M7 T8's checkpoint and T8b, 2026-12-16)

The user ran kit `m7a` (parts 1 to 6; notes `clients/out/win/m7a-notes.txt` and the log `m7a.txt`
on the user's machine): parts 3, 4 and 5 good; the findings below. Each was read from the
original (`Heroes3.exe`) or the recordings before its fix, by read-only agents (one finding a
section); the fixes by one agent at a time on `map-client/e24-m7-t8b`.

- **Sounds** (the systemic finding): no map dialog played a sample (play's `Dialog::sounds()`
  defaulted to none; no M6 or M7 sequence a sound run). The process now keeps the sound ledger
  `docs/exe/sounds.toml` (shared #1719, `docs/08-work-process.md` "Sounds"). Built: every button of
  every map model plays `button.wav` at its press, its re-entry while held where the model keeps a
  held button, and its key (`button_press` 0x456860; `h3_ui::press`, `input::button_down`,
  `message::Open`'s samples; `Dialog::sounds()` without a default); the build's show plays
  `buildtwn` after the pieces' second draw, before the dissolve (0x5D6D35, 0x5D6E19); the
  Transformer's Convert the last converted stack's death sound (one channel, 0x566CE9); every
  level-up over the town screen `nwherolv` before its dialog (0x4DAA2B). The spell book's purchase
  plays only its box's press (the original's). *Provisional:* the samples at the effects' volume
  (no volume in `Cue::Effect`; the original's press at 64): the press's own since T9, §7.102. Built at T9 (§7.89 to §7.91): the press
  sample at the re-entry of a town screen's held button, the show's wait for `buildtwn`'s end (with M6's T9: the
  window's focus and the player's switch end or drop it, design-m6 §6.62), the Transformer's sound cut at its close.
- **The music at the close** (the user: a cut, silence, the town's track again, then the map's):
  the original asks for no music at the town screen's close (`town_screen_done`); the town's track
  plays on until `hero_select` of a hero on another terrain (0x418117), a click's walk's end
  (0x408153) or a key's step (0x40908D) asks. Play asked for the map's track at the close (an
  emptied queue until after the fade in): gone; the close reports its last track (`Closing`'s
  `music`). The walk's terrain track, asked before its last tile's visit here, comes after
  it since T9, as the original's (§7.102).
- **The map's clicks** (K1): an own-turn click follows `tile_click_path` 0x40A5D0: with no hero
  selected (or one on another level) an own hero on the tile is selected, else an own town (body
  or entrance) selected, opened only by a click on the selected town; with a hero selected its own
  tile opens its screen and a town's body selects the town. A hero on a selected town's entrance
  is selected at the first click (`screen_at` gone, the other turn's `wait_click` shared). The
  cursor was already the original's.
- **A turn's first selection** (R7): every human turn's start selects `next_hero_find`'s first
  awake hero that can move, else town 0, else none (`player_turn_start` 0x4CCA94;
  `Kingdom::turn_selection`), replacing the earlier selection; the game's start its first hero
  (0x40778C). A new game with no hero: ours town 0 (the original's byte stays 0, not recorded).
  52 drawn adventure sequences unchanged.
- **Play's pacing** (K2: the outline late): play's host woke only on input or after 250 ms, so
  the town's outline came 250 ms after a move and its frame steps and fades were skipped; a
  hosted dialog now gives its deadline (`Dialog::due()`, the town's `Screen::next_due()`: the fades,
  the frame steps, a build's show, the windows' clocks; the recruit dialog's cards), and the close's
  fade out runs on the host's time (+50, +100). The window games read back exact, 73 frames shown
  where 40 were (`town-build`).
- **The screen's dead clicks** (K9): a left click or press the original answers with nothing (the
  panel's pictures and texts, the hall's and fort's icons, the income, the cells, the bars' crest,
  pictures and counts, the resource bar's picture, disabled arrows, empty list slots, an empty part
  of the view, buildings 20, 27 to 29, the Conflux's 22, the 23s that open nothing) is silent; a
  window not built yet keeps its notice. The Portal of Summoning's click opens its hire (0x5D3BDC),
  an empty one TCOMMAND 30's box (`map.town.portal-empty`).
- **A refused hire** (review item R4): the original never shows a box for want of resources
  (Recruit and Max disabled); no room shows GENRLTXT 18 over the dialog, which stays open (ours
  already); another refusal of the engine's keeps the report line.
- **A hero out of the garrison** (R9): `hero_place` 0x4D7900 faces it right (0x4D79A1) and keeps
  its sleep (+0x11C untouched); ours now (MCL-Q58's view facing dropped for it). `town-heroes`'
  `back-two` shot shows Orrin facing right.
- **An event's Shipyard** (R5): the recordings' model `EventTowns` asks the engine's game for each
  town's boat spot (`town_boat_spot` 0x5C0C90; play already the engine's); the Grail's forbidding
  changes no event's box; the level-2 dwelling's roll seed 0, no recording on it.
- **The game's first day's boxes** (`MCL-STUB-8` lifted; the town lane's E09 T92a
  `GameStartEvents`): play's record reads them unfolded; the view before them rebuilt
  (`town::fired::before_start`: the treasury less the gains plus the losses, the day's timed
  events and the events' builds taken off) for `town::fired::of`, kept as `Played::opening_fired`;
  `Painter::opening_starts` lays them out with their sum taken off the start's resources (no gain
  counted twice): a hot seat's on the opening's cover after the start's redraw (`seat-town-start`,
  `seat-start` exact), a single game's at 0 after the redraw (`Start::opening`, *provisional*: not
  recorded). *Provisional:* a town event that adds creatures and builds nothing: the counts before
  it the setup's (the client's TWN-GRO-005; the start sends no view before them: the town lane
  asked); the start sends no Stables mark for a town's visitor, so a day-1 Stables gives no box
  (the town lane asked). Judgement Day's window file takes Red's day-1 box with one Enter
  (0xc41d50f53810521c unchanged).
- **Open (R8 (a), minor; built at §7.84):** at an opening the original gives the Vortex's box to the town's owner
  and the other visit boxes to the hero's owner, each when that player is "human here" (every
  human in a hot seat); ours the viewer's own hero's alone (§7.21): they differ with an ally's
  hero only. A computer's turn out of sight shows none in both.
- **Faithful, shown to the user:** the switch's darkening (`town_screen_load` 0x5C6C74, 0x5C6DDA;
  `list-three-slot` 450 to 650); the resource bar (`aresbar.pcx`, the adventure's, `castle-hover`'s
  whole frames exact against the user's Complete install); a town event's box over a hot seat's
  cover (`seat-town-event`: the boxes before the map shows; the first day's after the redraw); the
  Blacksmith's "Build a new %s" (GENRLTXT); the Den's guild window with no fade (0x4AA25E), its
  Exit's press sample now played; the hero list's bars with no numbers (their hover the
  portrait's: an HD mod feature).
- **Sounds:** `button_press` 0x4568B8, `town_screen_show_build` 0x5D6D35 and 0x5D6E19,
  `transformer_convert` 0x566CE9, `hero_level_up` 0x4DAA2B (over the town screen) built; the
  town's faction track (0x5C6CFA) built before; the Tavern's `buildtwn` (0x5D83D1) `MCL-STUB-7`.

### 7.64 The hand test of kit `m7b` and its fixes (M7 T8c, 2026-12-21)

The user ran kit `m7b` (notes `clients/out/win/m7b-notes.txt`, log `m7b.txt`, records
`m7b-out/` on the user's machine): parts 1, 6 and 8; part 2's run took no command, parts 3, 4, 5
and 7 not run (3 to 5 good at `m7a`). Part 6 (the Portal of Summoning's hire, new) good; the Den
of Thieves refused without a Tavern (as the original). Two findings of M7's, reproduced from the
log and the cues first:

- **The town's track after a walked-in town's quick close** (the user: the map's track came
  back mid-way; checked in the original: a quick close leaves the town's track playing). Read:
  `town_screen_open` 0x5BE210 runs inside the walk's visit (0x4080E9 `visit_and_update` →
  `town_visit` 0x4AB0BF), then `hero_select` of the visitor (nothing on the same terrain,
  0x418113), then the walk's end asks +0x58's terrain track unconditionally (0x408153). That
  request comes while the thread may still be fading the map's track out for the town's
  (`music_stop_fade`, 900 ms from the town's request at the load, `LOAD` 150 ms): `play_music`
  drops it, the name being the one opened last while its stream plays (0x59AD43 to 0x59ADA6), and
  the town's track opens and plays on; after the fade it is taken and the map's track comes back.
  Ours took it in the client's profile (MCL-Q12's fix: a track asked again during its own
  fade-out becomes the pending one): cues `32541 step-stop`, the close at about 34 660, `34827
  music-again Grass`, `35904 heard Grass`. **Built:** the walk's and the key's end's repeat
  (`Cue::Again`) goes through the original's filter whatever the profile (`audio::repeated`: not
  asked while the track the thread opened last is it; after a cover's fade always); MCL-Q12's fix
  stays a step's terrain change's (`Cue::Music`), its answer amended. So a close whose request
  lands within the fade (about 0.9 s from the screen's load) keeps the town's track, as the
  original; a later close brings the map's back, as the original (by the reading, not recorded).
- **A hero into the garrison and out again on one screen** (part 1 at 1 139 778 ms: `Enter`, then
  `Leave`; the close's "heroes gone [], come []"): the close compared the views at the opening
  and the close only, where the hero stood on the entrance in both, so he kept his facing; the
  original's `town_visitor_to_garrison` hides him (`hero_hide` 0x4D76E0) and the leave places him
  (`hero_place` 0x4D7900: +0x47 = 2, facing right; +0x11C, the sleep, untouched). **Built:**
  `town_play::Hosted::placed` (each taken `Leave`'s or `Swap`'s garrison hero, from the session's
  view before the command), `engine::town_after`'s `placed` (a placed hero on the map in both
  views: gone and come, so a new map hero on the entrance facing right, the old one left, its
  sleep kept by the model) and play's `come_out` with them (the map hero's id noted at its new
  index). `town-heroes`' play game unchanged (its placed heroes were off the map at the opening
  or the close).
- **Routed:** part 8's right presses on the adventure map (the hero list's and the town list's
  rows, the map's objects) show no popup: not M7's (the adventure screen's quick views), the
  lane's inbox.
- **Sounds:** none new; the ledger's 0x408153 and 0x40908D name `Cue::Again`'s drop.

### 7.65 The town's Shipyard and the Conflux's University read (M7 T6e1, 2026-12-21)

T6e cut by the user at its start (2026-12-21): T6e1 the two dialogs M6 built for the town screen
to host first (M6's T6a and T6b: the inbox's entries of 2026-12-16; design-m6 §6.31, §6.32), the
market, the Tavern and the Castle Gate after. Read again whole: `town_screen_proc`'s case 6
(0x5D36B4 to 0x5D3864, named `town_shipyard_click`), its building 21 case (0x5D3A10 to 0x5D3B05,
the Conflux's `town_university_click` 0x5D3AEF) and `town_university_open` 0x5D2DA0.

- **The Shipyard** (`town_shipyard_click`): the right flag the description (as every case); else
  the screen's Exit set aside (0x200/5 with 0x4008: state 14, drawn disabled under the dialog:
  recorded), 64 boats in use GENRLTXT 52 at (208, 40), else M6's dialog with the town's faction
  (`shipyard_dialog_create`: its boat by faction, Build disabled for a current player not human
  and below 1 000 gold or 10 wood, no treasury test before it), run modally and destroyed (the
  screen under it restored by the dialog, no `town_screen_refresh`), `resource_bar_redraw`; Build:
  `create_boat` at the town's spot for the viewing player, then `town_screen_show_build` with the
  ship (20: its dissolve, flash and refresh; it clears Exit's 0x4008 at its end), then the price
  taken and the bar redrawn; every path Exit's 0x4008 cleared and the switch's end (no click's
  end, no hover). No owner, hero or spot test (TWN-QUIRK-19: the engine refuses an occupied spot;
  the ship's click zone covers the dock's, so the click reaches the ship and does nothing).
  **The engine's 64 boats are no limit** (ADV-QUIRK-32): GENRLTXT 52's box never shows in ours.
- **The University** (`town_university_click`): `town_university_open`, then `resource_bar_redraw`
  whatever it showed. The student: the visitor, else the garrison hero; the upper bar's selection
  (+0x12C equal to +0x11C, the slot +0x130 not read: a stack or, since §7.84's T6E-1, the
  portrait) makes the garrison hero the student when there is one (an ally's hero: §7.84, T6E-4). No
  hero: building 21's description by `message_box` style 1 at (−1, −1) with the picture 22 +
  faction, 21 (the right press's box as an OK box, as §7.37's description boxes). Else
  `university_dialog` with Fire, Air, Water and Earth Magic and the flag 1 (at (135, 206), the
  Conflux's building), `university_dialog_run` (modal, no clock), destroyed. The engine's
  `TownCommand::University { town, hero }` opens the decision (TWN-UNI-001), M6's dialog draws it.
- **Another player's turn** (the inbox's 2026-12-11 entry): the Shipyard's Build disabled; the
  University's changing controls disabled; a window over the screen dropped by
  `town_play::Hosted::cancel`.
- **Sounds:** the press sample (`button.wav`) of the boat dialog's Build and Cancel and of the
  University's OK, Buy, Cancel and its box's OK (the ledger's `button_press` row, `h3_ui::press`
  through M6's message box and `h3_map_view::university::Open::sounds`); the ship's show's
  `buildtwn.82M` (the ledger's 0x5D6D35, `town_screen_show_build`); no other site (`exe.py sounds`:
  none in the dialogs' functions nor in the two cases).

### 7.66 The town's Shipyard and the Conflux's University recorded (M7 T6e1, 2026-12-21)

Two situations (`castle-shipyard-poor`: `castle-shipyard`'s Castle with 5 wood; `conflux-university`:
a Conflux with the Mage Guild and the Magic University, Red's Wizard on its entrance knowing Fire
Magic at Basic, the visitor selected: the second hero's selection is the turn start's) and four
sequences, each recorded twice with the same timeline (`ok`). The harness keeps the boat dialog's
items as the services' (`service_over_items`) with its boat's frame apart (`boat`, not a picture:
it steps every 100 ms) and its overdue step waited for as the Blacksmith's (`town_overdue`), the
University's by `hero_over_items` (its ids share the town dialog's).

- **`shipyard-build`** (`castle-shipyard`, `every = [[1300, 2600]]`: the ship's show): the dialog at
  400 (box (235, 106), 329 × 388; `top boat`), the cursor kept (none set), the boat stepping at the
  town's deadline as it was (450), then every 100 ms; Build's and Cancel's hovers in the status
  line; Cancel's click at 900: the town at once (`top town`), the dialog's place restored, the
  status line the hover at the click's point (GENRLTXT 508), the next step at the boat's
  deadline. Again at 1 100, Build at 1 300: the town (`shown` with 20), `item 30720 14 4` (Exit
  disabled in memory, drawn disabled since the click), the ship's show (the dissolve to 1 828, the
  flash to 2 528), then `item 30720 6 4`, the bar's 10 wood and 19 000 gold, the hover at the
  mouse, the steps due (2 678).
- **`shipyard-poor`** (`castle-shipyard-poor`): Build disabled (state 12), its hover nothing, its
  click nothing; Escape's release closes it with no hover (the status line the Shipyard's).
- **`university`** (`conflux-university`, `seed = 1`): the dialog at 400 (`top university`, box
  (135, 206), 465 × 388), no cursor of its own and no tick (the town's deadline kept); a right
  press on Fire's icon `top message` with the default cursor (hidden: held), its release back;
  Fire's click its box (`top message`, GENRLTXT 605), Enter's release back; Water's page (`top
  university_buy`), Cancel; Air's page, Buy (Air learned: its bars' frames 0); OK's click at
  2 200: the town, the overdue step at once (`due 2350`), the hover at the click's point (a
  creature's "Select"), the bar's 18 000 gold.
- **`university-none`** (`conflux-all`, no hero): the description's OK box at (240, 140),
  320 × 320, `hallelem.def` frame 21; Enter.
- **Sounds:** as §7.65 (the captures keep the volume 0).

### 7.67 The town's Shipyard and the Conflux's University drawn (M7 T6e1, 2026-12-21)

All four exact (44, 17, 25 and 8 screens), their digests in `timelines/drawn.txt`; the other 68
drawn town sequences exact with the same digests.

- **The model** (`town::sequence`): a click on the Shipyard (6, every faction's) asks `Ask::Shipyard`,
  one on a Conflux's 21 with a student `Ask::University(bar)` (`Screen::student`, the read's
  test), without one building 21's description box (`left_box`); both open a host's window
  (`Window::Shipyard`, top `boat`; `Window::University`, top `university`) with the town's
  procedure held and its deadline kept (`open_service`). The boat dialog moves the deadline as the
  creature dialog's idle tick (100 ms or the lateness) and sets Exit disabled (drawn so, as the
  hire's), through the ship's show too (`ship_shows`). What shows over the University is the
  host's to tell (`Screen::window_top`: `university`, `university_buy`, `message` with the box's
  default cursor and back). At their close (`window_closed`): the town again, a close by the
  mouse's button the hover where it moved (`window_click`: a key none, recorded), the steps due;
  Build's the ship's show (`ship_show`: `show_build` with 20 over the facts after it, the hall's
  sizes, `item 30720 14 4`, at its end `6 4` and no hall's refresh, `Show::ship`).
- **The hosts:** `town_play::shipyard` lays out M6's `h3_ui::shipyard` with the town's faction's boat
  (its group 7's frames from the kit), `h3_map_view::shipyard::town`'s facts (the original's
  price, Build by the viewer's treasury and the turn) as `town_play::Over::Shipyard` (its inputs
  `Over::step_boat`, its boat `Over::tick` at each deadline move from its install, Build the
  engine's `BuildBoat`). The replay (`town_frames`): Build through its engine game, the facts after
  it play's (`keep_panel`, without `--engine` `keep_bars`), the price on its resource bar at the
  show's end (`Screen::shows`); the University's `TownCommand::University` through its engine
  game, `university_play::University` (its answers through `university_play::Answers`, the
  session's or the engine game's), the sequence's inputs as the window's
  (`university_inputs`), the cursor hidden under a held popup, the bar from the engine's treasury
  at its close after a purchase.
- **Sounds:** as §7.65; the ship's show plays the build's sample (`BUILD_SAMPLE` at its dissolve).

### 7.68 The town's Shipyard and the Conflux's University in play (M7 T6e1, 2026-12-21)

`town_play::Hosted` hosts both in place of `Notice::TownWindow` (`MCL-STUB-7` narrowed).

- **The Shipyard:** `Ask::Shipyard` lays the dialog out from the view (the faction, the viewer's
  treasury, `Fixed::waiting`: Build disabled on another player's turn) as an `Over`; Build sends
  `TownCommand::BuildBoat` through the session (`Hosted::boat`; refused: closed as by Cancel), the
  facts after it with the town's ship standing (the original's show builds 20 whatever the screen
  query answers) given for the ship's show, the screen's own facts (the resource bar) its at the
  show's end (`after_show`). At the screen's close the map puts the boat on the town's spot
  (`TownAfter::boats`: the view's empty boats on tiles where the opening's had none,
  `Loop::put_boats`; shown from the next draw).
- **The University:** `Ask::University(bar)` sends `TownCommand::University { town, hero }` (the
  student by the bar, `Bars::heroes`), M6's `university_play::University` laid out from the
  engine's decision; its inputs the window's while it shows (`university_input`, the model given
  the mouse's point and whether a button closed it), `Screen::window_top` told at each change of
  what shows; at its close after a purchase the screen's facts the view's (the resource bar,
  0x5D3B00). **On another player's turn it opens nothing** (`MCL-STUB-208`: play lays the dialog
  out from the engine's decision, which only the command opens).
- **The play games** (release build): `town-shipyard.window.txt` on `castle-shipyard` (the dialog,
  Build's hover, Cancel, Build: the ship's show and 19 000 gold, 10 wood; the ship over the dock, a
  click there nothing; the map with the boat on the town's spot): read back 42 of 42 frames
  exact, afresh 50 of 50, headless 43 of 43; `town-university.window.txt` on `conflux-university`
  (the dialog, Fire's box, Water's page and Cancel, Air bought, OK: 18 000 gold): 42 of 42, 51 of
  51, 44 of 44.
- **Tests:** `play::tests::play_s_town_screen_hosts_the_shipyard_and_the_university`
  (installation-gated): the boat stepped at a tick, Build taken (1 000 gold, 10 wood, a boat more
  in the view); the University's box, Buy (2 000 gold), OK, its press samples; on another
  player's turn the ship over the dock (no dialog) and the University not opened. The model's
  `the_shipyard_s_*` (hall tests), `the_university_s_*` and `without_a_student_*` (windows tests),
  `shipyard`'s `a_towns_dialog_*`, `town_after`'s `a_boat_the_screen_built_is_put_on_the_map`,
  `university`'s `top`.
- **Sounds:** as §7.65: Build's and Cancel's presses (`Over::sounds`: the dialog's message box's),
  the University's (`University::sounds`), the ship's show's `buildtwn` (the model's `started`).

### 7.69 The town's Tavern read (M7 T6e2, 2026-12-21)

T6e2 taken whole by the user with `MCL-STUB-208` (2026-12-21): M6's tavern dialog (design-m6
§6.34 to §6.36: `h3_ui::tavern`, `h3_map_view::tavern`, `tavern_play::Tavern` and the guild's
window over it) over the town screen. Read: `town_screen_proc`'s building 5 case (0x5D3696,
`town_tavern_case`) and building 22's Castle case (0x5D3B5A), `town_tavern_click` 0x5D82B0 whole,
`tavern_dialog`'s and `tavern_dialog_hint`'s tests of the turn again.

- **The opening:** a left press on the Tavern (5, every faction's) or on a Castle's Brotherhood of
  the Sword (22, the sub-switch's faction 0; it stands over the Tavern and wins the click map);
  the right flag the description as every case. No owner, hero or turn test. `tavern_from_map`
  cleared, the dialog at (202, 48) as the map's; Recruit disabled while the town has a visitor
  (TvrnInfo's third hint).
- **Cancel:** `town_tavern_click` returns at once; the case's `town_screen_refresh` (the view
  drawn again: a counters' step) and 0x5D4217 (no click's end: the hover where the mouse moved
  after a click, the steps overdue at once).
- **Recruit** (`town_tavern_click` 0x5D82FA to 0x5D846C): `town_tavern_hire` for the viewing player
  (the hero placed as the visitor, the guild's spells), `town_screen_refresh` (the view drawn
  again and shown: the resource bar's price at once), `screen_save_rect` of the lower bar (241,
  483, 494 × 64), the visitor's bar made again, `buildtwn.82M` (0x5D83D1), the dialog drawn unseen,
  both bars drawn, `screen_dissolve` of the bar's rectangle with −1 (eight steps of 33 ms),
  `wait_for_sample` (none in the captures: their effects are silent; in play since M6 T9, design-m6
  §6.62), `town_visit_buildings` for
  the hired hero (its visit's boxes), then the case's refresh and 0x5D4217 as Cancel's.
- **The Thieves' Guild** over the dialog as on the map (design-m6 §6.36): the viewer's tavern count.
- **Another player's turn** (design-m8 §8.25's row, read again): no rumour (0x5D7F7F); Recruit
  disabled, not hidden (0x5D824A: its vtable +0x24 with 0; M6's `h3_ui::tavern` hid it, a path
  the map never reached; changed); its hint not written at all (0x5D79D9: the status line the
  shared message buffer's last text; §8.25 had read the offer's name and class, corrected there):
  **ours an empty line** (**MCL-Q313** answered (c) by the user, 2026-12-22: `h3_ui::tavern`'s
  `hint`). The guild opens there as on the own turn in the original (0x5D7BE0: no turn test);
  **ours has its button disabled** (corrected at §7.84, T6E-3): the engine answers the guild's
  query only while the viewer's turn runs (**MCL-Q326** answered (a) by the user, 2026-12-22: no
  press, no T, no sample, an empty hint; `MCL-STUB-215` lifted).
- **Sounds:** the dialog's Recruit, Thieves' Guild and Cancel presses and the guild window's Exit
  (`button.wav` through `h3_ui::press`, the ledger's `button_press` row: `Tavern::sounds`); the
  hire's `buildtwn.82M` (the ledger's 0x5D83D1, built now); no other site (`exe.py sounds`: none in
  the cases nor in `town_tavern_click` but 0x5D83D1).

### 7.70 The town's Tavern recorded (M7 T6e2, 2026-12-21)

Two situations (`castle-tavern`: a Castle with the Tavern, no hero in it, 20 000 gold;
`castle-tavern-visitor`: the same with the Brotherhood over the Tavern and Red's hero on the
entrance; every army given by the map, so the engine's draws do not move) and two sequences,
each recorded twice `ok`. The harness writes the engine's two offers and its rumour into the
original's game at the staging (a sequence's `tavern = true`: `town_tavern_offers`, ours'
`h3-map-view tavern <situation> --offers`; the offers into Red's tavern and their heroes'
records, the rumour's RandTvrn row into game +0x4E419); the tavern's and the guild's items are
kept with the services' labels; `every` covers the clip (its frames change the screen with nothing
in memory) and the hire's dissolve. `setup.sh` ran with `H3_VIDEOS` naming `tavern-videos.vid`
too (the clip in the run's `VIDEO.VID`).

- **`tavern-hire`** (`castle-tavern`, `every = [[400, 2200]]`): the Tavern's click at 400 (`top
  tavern`, the clip's frames from 533, every 66 or 67 ms, the town's deadline kept), Recruit's
  hover; a right press on the first offer at 700 (`top hero`: its view-only screen, **the cursor
  hidden** until the release at 900, the clip paused and its next frame at 966); the second offer
  at 1 000; the Thieves' Guild at 1 200 (`top thieves`, level 1) and its Exit at 1 500 (the dialog
  drawn again whole, the clip resumed); Recruit at 1 700: `top town`, the view's counters one step
  on, the resource bar's 17 500 gold at once, the lower bar's dissolve 1 733 to 1 931, the new bar
  with the hero at 1 964 with the hover (GENRLTXT 508) and the overdue steps (`due 2114`).
- **`tavern-visitor`** (`castle-tavern-visitor`): the Brotherhood's click at 400, Recruit disabled
  (state 14), its hover TvrnInfo's third hint, Cancel's click at 800: `top town`, three counters'
  steps (the refresh and two overdue), the hover where the click was, `due 950`.
- **Sounds:** as §7.69 (the captures keep the volume 0).

### 7.71 The town's Tavern drawn and in play (M7 T6e2, 2026-12-21)

Both exact (37 and 15 screens), their digests in `timelines/drawn.txt`; the other 72 drawn town
sequences exact and the same. `town_play::Hosted` hosts the dialog in place of
`Notice::TownWindow` (`MCL-STUB-7` narrowed).

- **The model** (`town::sequence`): a left click on 5 or a Castle's 22 asks `Ask::Tavern`, a
  host's window (`Window::Tavern`, top `tavern`) with the town's procedure held and its deadline
  kept (`open_service`); what shows over it the host's (`Screen::window_top`: `hero`, `thieves`,
  the guild's held boxes). Its close: the town again, the view drawn again (the case's refresh),
  the hover after a click, the steps due; after a hire `Screen::hire_show`: the facts after it
  taken, the view drawn again, `buildtwn` started, the panel the facts after it from the first of
  eight 33 ms steps (`Screen::taken`), `Display::Blend` over the lower bar (241, 483 to 735,
  547), at its end the hired hero's visit's steps (`build_visit`'s, *provisional*: not recorded),
  then the refresh, the hover and the steps due (after a visit's steps the refresh and the steps
  due since §7.84, T6E-8: until then neither ran).
- **The dialog** (`tavern_play::Tavern`, M6's): `Place::Town { visitor, waiting }` (no decision;
  the visitor's refusal; on another player's turn no rumour asked and Recruit disabled), Recruit
  closing it with its slot (`Tavern::hired`) and Cancel with nothing sent, `Tavern::top` for the
  model; its session lent through `tavern_play::Answers` (play's session, the replay's engine
  game: its rumour and guild by the engine's queries) and the guild's through
  `thieves_play::Reads`. The cursor hides over an offer's held hero screen (recorded; M6's arrow
  before, the map's too now).
- **The hosts:** play's `town_play` lays it out at the click (`tavern_open`, the town's visitor
  from the view), gives it the window's inputs and passes (`tavern_input`: its rumour and guild
  asked again, its clip's frames, `Dialog::due` its next frame), draws it over the town, at its
  close sends `TownCommand::Hire` through the session (`hire_hero`: the facts after it given to
  the model and the panel's from the dissolve's first step, the resource bar's at the close since
  §7.84's T6E-7, the hire's events' visit by `levels::visiting`); the hired hero reaches the map at the close as the screen's heroes come
  out (`engine::town_after`). The replay (`town_frames`) the same on its engine game (the price
  on the resource bar at the close).
- **The play game** (release build): `town-tavern.window.txt` on `castle-tavern` (the dialog, an
  offer held, the second selected, the guild and its Exit, Recruit: the hero into the lower bar,
  17 500 gold; the map with the hired hero on the town's entrance, selected): read back 41 of 41
  frames exact, afresh 50 of 50, headless 42 of 42.
- **Tests:** `play::tests::play_s_town_screen_hosts_the_tavern` (installation-gated: the rumour,
  the held screen hiding the cursor, the guild's Exit, the hire's `Hire` and `buildtwn`, 2 500
  gold and a hero more; on another player's turn no rumour, Recruit refused, Cancel sending
  nothing); the model's `the_tavern_and_a_castle_s_brotherhood_*`, `the_tavern_s_dialog_holds_*`,
  `a_tavern_s_hire_dissolves_*`, `a_hired_hero_s_visit_*`; `h3_ui::tavern`'s
  `recruit_refused_and_not_a_humans_disabled`; the tavern command's `--offers`.
- **Sounds:** as §7.69: the dialog's and the guild's presses (`Tavern::sounds` through
  `Hosted::hear`), the hire's `buildtwn` (the model's `started`).

### 7.72 The Magic University on another player's turn (M7 T6e2, `MCL-STUB-208` lifted, 2026-12-21)

The original opens the Conflux's University with no test of the turn (design-m8 §8.25; its
trades the current player's), answered by the user as MCL-Q103 (a): the window opens, its
changing controls disabled. Not recordable under Wine (no network game: TRAPS, Wine's
DirectPlay); checked by the unit and play tests instead.

- **Built:** `h3_map_view::university::waiting` lays the dialog out from the view with no engine's
  decision (a server refuses `TownCommand::University` off the player's turn): the town part's
  four schools and price (`h3_towns::check_university`'s parameters; a school the scenario bans not
  left out, *provisional*), each slot's state for the student by the engine's
  `h3_heroes::university_slot` on the view's facts of the hero; `open_visit` with no gold, so Buy
  stays disabled on every purchase's page; `university_play::University::open_waiting`, whose OK
  closes it with nothing sent. `town_play::Hosted::university_open` opens it so (the marker and the
  stub's block gone).
- **Tests:** `tests/university.rs`'s `on_another_players_turn_a_town_s_university_lays_out_from_the_view`
  (the schools, the price, a known school's slot, none without the student's facts); play's
  `play_s_town_screen_hosts_the_shipyard_and_the_university` (Blue's turn: the dialog opened,
  Water's page with Buy disabled, OK closing it, no command).
- **Sounds:** the University's own (§7.65); nothing more.

### 7.73 The market's windows over the town screen read (M7 T6e3, 2026-12-22)

T6e3 taken whole (the user's cut of T6e, 2026-12-21; this run's worker "market"): M6's market window
(design-m6 §6.37 to §6.40: `h3_ui::market`, `h3_map_view::market`, `market_play::Market`) over the
town screen. Read: `town_screen_proc`'s cases 14 (0x5D3869, named `town_marketplace_click`), 17
(0x5D3CDC, `town_artifact_merchants_click`) and 21's Stronghold (0x5D3B0A,
`town_freelancers_guild_click`) to their shared end, `town_marketplace_trade` 0x5E9FE0,
`town_artifact_merchants_trade` 0x5E9D20 and `town_freelancers_guild_trade` 0x5E9EA0 whole,
`market_window_run`'s opening and end again; the rules are E09's survey (`E09-trades.md` §2).

- **The Marketplace (14,** every faction's): a left press for a human current player who owns the town
  (0x5D387F, 0x5D3896; else nothing, no message), the window on screen 0 with the town's visitor, or
  without a hero.
- **The Artifact Merchants (17** of the Tower, the Dungeon and the Conflux) on screen 2 and **the
  Freelancer's Guild (21** of the Stronghold) on screen 4: no owner and no turn test. Without a
  visitor (the town's +0x10) **GENRLTXT 274 with BLDGSPEC's name of the building** by `message_box`
  style 1 at (−1, −1), no picture (0x5E9D2E, 0x5E9EAF: the Blacksmith's box, §7.37), no window. Every
  other faction's 17 and 21 as before (§7.37; the Conflux's University §7.65).
- **Which hero counts:** the visitor alone, in all three; neither the garrison hero nor the bar
  selected (+0x12C, a stack or a portrait) is read (unlike the University's and the Transformer's).
- **The end** all three share (0x5D38A1, 0x5D3B0F, 0x5D3D67 to 0x5D3DEB), whatever the entry showed, the
  refusal's box too: `resource_bar_redraw` (1, 1), then the click's end as `town_garrison_click`'s
  (both bars' selected places −2, **the split mode +0x1C4 off**, both bars drawn again from their
  heroes' armies, the selection and the target cleared, Split disabled), then the switch's end
  0x5D4217: **no `town_screen_refresh`** (no counters' step), no hover of its own.
- **The window** at (100, 3), kind 0, the arrow cursor set and shown once, as it opens
  (`market_window_run` 0x5EA185: drawn at the mouse at once), no clock (the town's frame deadline
  kept). Its buttons at a town (E09 survey §2.2): screens 0's and 1's to the merchants only for
  factions 2 and 5 (0x5EAAE1, 0x5EB2D3: **a Conflux's never**; in the client's profile shown there
  too, **MCL-Q314** answered (b) by the user, 2026-12-22, the original's for the comparisons:
  `Bugs`), 0's to the guild for 6, 2's, 3's and 4's always.
- **Another player's turn** (design-m8 §8.25's rows): the Marketplace's click nothing; the guild and
  the merchants open in the original, their trades the current player's: ours the guild's window
  read-only (MCL-Q103 (a)), the merchants' too since §7.88 (**MCL-Q315** (a): their stock
  told with the town screen's facts).
- **An ally's visitor at an own town** is served in the original and by the engine never (E10
  decision 24, the user's): ours shows the refusal's box, never a dead click (§7.99); at an ally's town
  the viewer's visitor opens the merchants and the guild (`TownCommand::Market`: E10 T3c2).
- **Sounds:** the press sample (`button.wav`) of the window's Trade, Max, its screens' buttons, the
  backpack's arrows and OK, and of the boxes' OK (the ledger's `button_press` row, `h3_ui::press`
  through `h3_map_view::market::Open::sounds` and the town screen's own box); no other site
  (`exe.py sounds`: none in the three cases, the three entries nor the window's functions).

### 7.74 The market's windows over the town screen recorded (M7 T6e3, 2026-12-22)

Four situations (`dungeon-market`: a Dungeon with the Marketplace and the Artifact Merchants, Red's
Knight on its entrance with two stacks, wearing the Helm of the Alabaster Unicorn;
`dungeon-market-none`: the same with no hero and a garrison stack; `stronghold-market`: a
Stronghold with the Marketplace and the Freelancer's Guild, the visitor with three stacks;
`conflux-market`; Red's treasury Normal's start, every army the map's) and six sequences, each
recorded twice `ok`. The harness writes the engine's seven of the merchants into the original's
game at the staging (a sequence's `merchants = true`: `town_merchants_stock`, ours' `market --town`'s
`stock` line into game +0x1F664: the new game draws its own); the window's items are kept with the
services' labels, the shown ones alone (its hidden frames' states are M6's `market` recordings').

- **`market-trade`** (`dungeon-market`): the Marketplace's click at 400 (`top market`, box (100, 3),
  601 × 593; **the arrow cursor drawn at the mouse at once**; no item entered: the status line empty
  until the mouse moves), wood picked at 600, gold at 700, Max, Trade at 900 (20 wood for 500 gold: one
  Marketplace), the transfer's hint and page at 1 100 (**a new screen's status line empty until the
  mouse moves**, no cursor set), 20 ore to Blue, screen 0 again, OK's click at 1 700: `top town`, the
  resource bar's 20 500 gold at once, the hover where the click was (GENRLTXT 508), the overdue
  step at once (`due 1850`), **no counters' step more** (no refresh).
- **`guild-sale`** (`stronghold-market`): the guild's click at 400, a slot's right press at 600 (`top
  creature`, the map's creature dialog at (119, 20), the cursor hidden to the release), the first
  stack sold whole for gold, four of the third for wood, screen 0 and back by its button 20, Escape's
  release at 1 950: `top town`, the visitor's bar after the sales and the resource bar at once, no
  hover.
- **`merchants`** (`dungeon-market`): the visitor's stack selected, the merchants' click at 500
  (screen 2), an artifact bought for gold, an entry's box held (`top message`, the cursor hidden),
  screen 3, the Helm sold, the Catapult's GENRLTXT 22 (`top message`, the default cursor), OK's
  click at 1 900: the selection cleared, the bar.
- **`merchants-none`** (`dungeon-market-none`), **`guild-none`** (`stronghold-all`): GENRLTXT 274's box
  at (240, 204), 320 × 192; Enter's release: the selected garrison stack's frame gone, Split
  disabled, no hover (the status line the click's).
- **`conflux-merchants`** (`conflux-market`): screen 2, then screens 0 and 1 without the button to the
  merchants (MCL-Q314), OK.
- **Sounds:** as §7.73 (the captures keep the volume 0).

### 7.75 The market's windows over the town screen drawn and hosted (M7 T6e3, 2026-12-22)

All six exact (30, 30, 31, 13, 8 and 13 screens), their digests in `timelines/drawn.txt`; the other 74 drawn town sequences exact
and the same; with `--engine` all six exact too. `town_play::Hosted` hosts the window in place of `Notice::TownWindow` (`MCL-STUB-7` narrowed).

- **The model** (`town::sequence::market`, its own module): a left click on the three buildings asks
  `Ask::Market(screen)` (`market_at`), shows the refusal's box (`market_refusal`) or does nothing
  (`market_nothing`), as §7.73; the host's `Window::Market` (top `market`) with the town's procedure
  held and its deadline kept (`open_market`: `open_service` and the arrow cursor at the mouse);
  what shows over it the host's (`Screen::window_top`: `creature`, `message`). Its close
  (`market_closed`): the town again, the click's end, the facts after a trade, the hover after a
  click, the steps due; the refusal's box's close the click's end alone (`Screen::refusal`).
- **The window** (M6's, additive): `h3_map_view::market::open_at` opens the engine's decision on
  the screen the building opens with the original's buttons of the town's faction
  (`town_buttons`); `waiting` and `open_waiting` lay the guild's out from the view on another
  player's turn (the lots by the engine's own `MarketParams` at the viewer's count of
  Marketplaces; checked against the engine's decision field by field), read-only by
  `h3_ui::market::Open::wait` (Trade disabled on every screen); `Open::pointed` (the mouse at the
  opening, no hover); after a screen's button no hover until the mouse moves (the map's too now).
  `market_play::Market::open_on` with `Place` (`Map`, `Town`, `Waiting`), `top`, `hides_cursor` (a
  held box hides it, the map's window's too now), `sent`.
- **The hosts:** play's `town_play::market` (own module) sends `TownCommand::Market` through the
  session, lays the window out, gives it every input (the mouse kept for the press after the close),
  and at its close after a trade gives the facts after it from the view (both bars, the resource
  bar in the same pass); a late town screen's answer waits for the close (`poll_screen`). The replay
  (`town_frames::market`) the same on its engine game, lent to the window as a `Session` (`Lent`);
  after a sale of the visitor's army the next kept part's facts, with `--engine` play's.
- **On another player's turn:** §7.73's; a kept message drops the window (`Hosted::cancel`).
- **Sounds:** as §7.73, taken by `Hosted::hear` and at the close.

### 7.76 The market's windows in play (M7 T6e3, 2026-12-22)

- **The play games** (release build): `town-market.window.txt` on `dungeon-market` (the
  Marketplace: 20 wood for 500 gold, 20 ore to Blue; the merchants: an entry's box held, one bought,
  the Helm sold, the Catapult's box; the resource bar after each close): read back 43 of 43 frames
  exact, afresh 52 of 52, headless 44 of 44; `town-guild.window.txt` on `stronghold-market` (a slot's
  creature dialog held, a stack sold whole for gold and most of another for wood, screen 0 and
  back, Escape: the visitor's bar after them): 42 of 42, 51 of 51, 43 of 43.
- **Tests:** play's `town::market` (installation-gated, each on a game of its own): the
  Marketplace's trade and transfer, the merchants' purchase and sale through its button, the mouse
  after the close; the guild's sale and its held dialog; the refusal's box and the Marketplace
  without a hero; on another player's turn the guild read-only with nothing sent, the
  Marketplace's and the merchants' clicks nothing. The model's `market::tests` (each building's
  screen, an ally's town and visitor, another's turn, the refusal with a stack or a portrait
  selected, the close with Split's mode on, by a click and by a key);
  `tests/market.rs`'s `on_another_players_turn_a_guild_s_window_is_the_engine_s_own_read_only` and
  `a_town_s_window_opens_on_the_screen_asked_with_its_faction_s_buttons`; `h3_ui::market`'s
  `a_waiting_window_s_trade_stays_disabled_on_every_screen`; the harness's
  `test_the_merchants_stock_written_is_the_engine_s`.
- **Not recorded:** an ally's town and an ally's visitor (no two humans on one team under Wine), another
  player's turn (TRAPS: Wine's DirectPlay), a town's window at two or more Marketplaces (the rates the
  engine's, E09 T54), a purchase that completes a combination (M6's T6h), the turn's time
  expiring with the window open.

### 7.77 What T6e3 leaves (M7 T6e3, 2026-12-22)

- **MCL-Q314** (a Conflux's Marketplace without its merchants' button: answered (b), built, §7.73)
  and **MCL-Q315** (the merchants on another player's turn: answered (a), built, §7.88).
- **Not the original's (§7.99):** an ally's visitor at an own town shows the refusal's box (the engine
  serves none: E10 decision 24, the user's);
  with `quirk.town.visitor_only_trades` off (strict-fixed) the garrison hero trades by the engine's
  rule once the Marketplace's window is open, while the merchants' and the guild's clicks still show
  the original's box (as the Blacksmith's).
- The town screen's last notice is the Castle Gate's (T6e4).

### 7.78 The Inferno's Castle Gate read (M7 T6e4, 2026-12-22)

T6e4 taken by the user (2026-12-22): the town list dialog M6 built for Town Portal (design-m6
§6.28, `h3_ui::town_gate`) opened by a click on an Inferno's building 22 over the town screen, in
place of its notice. Read whole again: `town_screen_proc`'s building 22 case for the Inferno
(`town_castle_gate_click` 0x5D3B6D), `town_castle_gate` 0x5D8480, `hero_relocate` 0x41D930 for its
flags (0, 0, 0, 0), `town_screen_refresh` 0x5D5410; the list's slots, `town_screen_load`'s end and
the three switches at the points below.

- **The click:** the right flag the description (as every case); without a visitor (+0x10 −1)
  GENRLTXT 127 in an OK box (style 1, no picture, centred), the garrison hero never sent; else
  `town_castle_gate`. No owner and no turn test. Both end at 0x5D4217: no click's end, no hover.
- **The list:** `town_gate_dialog_create` with 0 (the picture `hallinfr.def` frame 22, 150 × 70 at
  (78, 40)), the static texts of kind 0x18 (JKTEXT 40 the title, 41 the line); each town of the
  screen player's list, in its order (+0x40), but the screen's, of the Inferno, with 22 ever built
  and no visitor (a garrison hero no obstacle); an empty list opens too. Every row listed takes the
  hero (the rows' own test is the same); the run and the rows as Town Portal's (§6.28).
- **Cancel** (the window manager's +0x38 −1): `town_screen_refresh`: every piece stepped and drawn,
  the resource bar, both bars, the panel, the whole screen shown.
- **OK:** the screen's town (+0x38) := the chosen; the old town's visitor `hero_relocate`d to its
  entrance with no sound and every flag clear: `view_shown` 0 through it, so nothing of the map is
  drawn or dissolved, no path cancelled, no music; `hero_select` (hero, 0, 0, 0) makes it the
  player's selected hero, the view's corner the entrance less (9, 8), the tile written,
  `reveal_disk` round it, then `adventure_hero_stop` shows it on the entrance (the town's visitor),
  its facing kept; `town_heroes_learn_spells` with 0 (both heroes); then a switch's steps:
  `busy_cursor_start`, `town_screen_pieces`, `town_screen_load` with 1 (the fades, the music, the
  bars with nothing selected), the hover at item −1, `busy_cursor_stop`; last
  `town_visit_buildings` for the new visitor alone (an Inferno's: the Order of Fire's box; no
  level-up). No points, no mana, no victory test.
- **The list's place is not written** (`town_screen_list_place` 0x6AAA50: the opening and the three
  switches alone write it): the town list's frame stays on the town left, whose slot then does
  nothing (0x5D42D4), the shown town's slot loads it again, Up and Down step from the town left.
  **MCL-Q320** answered (b) by the user, 2026-12-22: the client's list goes to the town shown, the
  original's kept for the comparisons (§7.80).
- **Split's mode** (+0x1C4) is not cleared by a switch nor by the jump, while the load clears the
  selected bar (+0x12C): the load's refresh reads that bar's army (0x5D54B0: the address 0 +
  0x6C) and the original ends there (run by a switch: a page fault at 0x5D54BC). Ours ends the mode with the selection at the load, a switch's
  too (**MCL-Q321** answered (a), 2026-12-22: a crash is always fixed; before, a switch kept it).
- **Another player's turn** (design-m8 §8.25): the list opens, a row selects, the OK never enabled.
- **Sounds:** the list's OK and Cancel, the box's OK (`button.wav`, the ledger's `button_press`
  row: `h3_ui::press`); the jump's load asks the Inferno's track (0x5C6CFA, the playing one: it
  goes on); `hero_relocate`'s sample and track sites pass none. No other site (`exe.py sounds`).

### 7.79 The Inferno's Castle Gate recorded (M7 T6e4, 2026-12-22)

Two situations (`inferno-gates`: Red's six towns, Ashford opened with Red's hero in it, its
destinations Briarwood (with the Order of Fire) and Elmgrave, the others not listed: a Castle, an
Inferno whose entrance another hero holds, one without the gate; `inferno-gates-many`: twelve
Infernos with the gate) and three sequences. The harness keeps the list's items with the services'
labels (kind `gate`) and a line `gate <first row's place> <selected> <count>`.

- **`gate-jump`** (`every` over the fades and the close): the list at the click's millisecond
  (400: `top gate`, box (247, 65), 306 × 469), the cursor kept (none set) and moved at the poll,
  the town's deadline kept, the OK disabled (state 38) until a row's press (600: the frame shown,
  the OK enabled at once); its click at 900: the dialog's place restored, the new town's pieces, the
  busy cursor, `list` unchanged; the old screen ½ at 950, ¼ at 1 000, Briarwood's load at 1 050
  (its track asked again), whole at 1 150 with the Order of Fire's box over it in that millisecond
  (GENRLTXT 583); Enter's release at 1 450: the steps due at once (the counters two on, `due
  1600`), the status line empty. The gate again at 1 600, the second row, Enter: the OK at its
  release (1 850), Elmgrave whole at 2 100 with its late steps. Ashford's slot at 2 300 nothing
  (`155 7 8`, its state alone); Down's release at 2 550: `list 1 1`, Briarwood, no visitor there and
  no box. Exit at 3 000: the map (seen in the local frames, not compared): the hero chosen with its
  status window, on Elmgrave's entrance at the view's middle though the town shown last has no
  visitor; Sleep and Cast a Spell still drawn disabled (the town selected before).
- **`gate-list`:** eleven towns: the bar's bottom arrow (500: the first row 1), the last row selected
  (600), the top arrow (700: its frame out of view, the OK still enabled); Cancel's click at 900:
  the town, the view's counters two steps on (the refresh and the step overdue), the hover at the
  click's point; Escape's release at 1 450 closes it again, no hover.
- **`gate-none`:** GENRLTXT 127's box at (240, 204), 320 × 192; Enter's release at 750: the click's
  text kept in the status line (no hover), the step overdue at once.
- **Sounds:** as §7.78 (the captures keep the volume 0).

### 7.80 The Inferno's Castle Gate drawn (M7 T6e4, 2026-12-22)

All three exact (42, 21 and 8 screens), their digests in `timelines/drawn.txt`; the other 74 drawn
town sequences exact with the same digests (after the two corrections below).

- **The model** (`town::sequence::gate`): a click on an Inferno's 22 with a visitor asks `Ask::Gate`
  and opens the host's window (`Window::Gate`, top `gate`, the town's deadline kept), without one
  the screen's own box (`map.town.gate.no-visitor`, no hover at its close). Its close: Cancel's the
  view drawn again, the hover after a click, the steps due; the OK's (`window_closed` with the
  facts of the town gone to given, `Screen::give`, the visit's steps by `Screen::visit`) a switch
  begun with the list's top and place as they were (`switch_begun`, a list's switch's too), the
  visit's boxes at its end before the first frame step. `Screen::shown_place` is the town the panel
  shows, `Screen::list` the list's own (the frame's).
- **Two corrections of the switch** the recording forced: **no hover at the load** (`loaded`:
  `town_screen_refresh` sends the last hover's text again; before, ours hovered at the mouse, the
  same text in every recording till now), and **a mouse's move within the item the last move found
  hovers nothing** (`Screen::mouse_over`, `moved_over`: `town_screen_proc` 0x5D48BD compares the
  item, or the building of the view, with the manager's +0x194, which a bar's click's end alone
  sets back to −1, 0x5D5112): the gate clicked again after the jump leaves the status line empty
  (1 600). Under a box the screen sees no move.
- **The list's frame** in the client's profile goes to the town shown from its load, the list moved
  as little as shows it (`gate::listed`; MCL-Q320 (b)); with `Bugs::Original` (the recordings) it
  stays on the town left.
- **What the OK leaves:** the original restores the list's shadow alone, so the list stays on the old
  screen through its fade out, without the selection's frame and its buttons up (recorded, 900 to
  1 049; at a Cancel the refresh draws over it): `h3_ui::town_gate::Open::left`, the host's until
  the load.
- **The list** (`h3_map_view::town::gate`): the towns (`targets`: the view's, each judged by the
  engine's own test, `h3_towns::castle_gate_built`, with no hero on its entrance), whether the
  engine sends the visitor (`sends`: the viewer's own, an ally's from the viewer's town with
  `TWN-QUIRK-29`'s flag), the dialog (`list`); `h3_ui::town_gate::Open::wait` (another player's
  turn: the OK never enabled). Hosted as `town_play::Over::Gate` (`town_play::gate::Gate`), play's
  and the replay's.
- **The replay** (`town_frames::gate`): the OK played in its engine game (`CastleGate`), the
  arrival's boxes its events' in both modes, the facts the next kept live part (`--engine`: play's);
  a kept part's town by its index in the game (`Still::town`: its `place` is the list's own, the
  town's left).
- **Sounds:** as §7.78.

### 7.81 The Inferno's Castle Gate in play (M7 T6e4, 2026-12-22)

`town_play::Hosted` hosts the list in place of `Notice::TownWindow` (`MCL-STUB-7` narrowed).

- **The jump** (`Hosted::jump`): the OK sends `TownCommand::CastleGate { town, target }` through the
  session (a refusal told, the list closed as by Cancel); the facts of the town gone to from the
  view after it with its screen's facts asked, given to the model and kept for the panel's from
  the load (`Jumped`: the old town's screen fades out with the facts it had); the arrival's boxes
  and level-ups by `levels::visiting` for the visitor alone. No `Switch` is sent (the engine's
  arrival teaches). A server's late answer waits for the load and the visit's last box
  (`jump_pending`).
- **A visitor the engine does not send** (an ally's hero under `strict-fixed`, or in the ally's own
  town): the box of a gate without a visitor instead of the list, told in the report
  (the original sends it, no box of its own exists: `TWN-QUIRK-29`, the user's, §7.99).
- **Another player's turn:** the list opens, a row selects, nothing is sent; a kept message drops
  it with the screen (`Hosted::cancel`).
- **The map at the close** (`reach::TownAfter::moved`, `revealed`; `engine::town_after`): each hero
  both views hold on different tiles, and the tiles explored since the opening (a build's reveal
  too). The loop puts the same map hero on its new tile facing as it did (`Loop::sent`), its path
  from the old tile gone, and explores the tiles; then the close chooses the visitor of the town
  shown last or, without one, the hero sent last (`Hosted::visitor`: `hero_relocate`'s
  `hero_select`; seen in `gate-jump`'s local frames after the close). *Built since at T9 (§7.98), and
  since E24 L11 its last case (design-last §9.118):* in that second
  case the original leaves Sleep and Cast a Spell drawn disabled until the next choice
  (`hero_select` with its last flag clear draws no button); ours draws them for the hero. Nor is
  a path laid before the town screen laid again from the new entrance (**`MCL-STUB-212`**; a probe
  whose destination lay behind the fog showed none, as ours). The sent hero's reach is asked again
  (`Stand::answers`: found by the play game, whose walk after the gate did nothing before).
- **The play game** (release build): `town-gate.window.txt` on `inferno-gates` (the list, Cancel,
  Briarwood with its box, on to Elmgrave, Exit: the hero chosen on Elmgrave's entrance, two tiles
  south on foot; four commands): read back 77 of 77 frames exact, afresh 91 of 91, headless 78 of
  78.
- **Tests:** play's `play/tests/town/gate.rs` (installation-gated: the jump, the box, the list's
  place, the hero selected at the close with no visitor shown, +1 Spell Power; another player's
  turn on a fresh game; a refusal and a late answer; the box without a visitor); the model's
  `sequence/gate/tests.rs`, `a_move_within_the_last_moves_item_hovers_nothing_again`;
  `tests/town_gate.rs` (the towns listed, the visitor sent under both profiles against the engine,
  the hero sent and the reveal, into and out of the other garrison); the loop's
  `a_hero_the_castle_gate_sent_*`; `h3_ui::town_gate`'s `on_another_players_turn_*`.
- **Sounds:** as §7.78: the list's OK and Cancel through `Over::sounds`, the box's OK the model's.

### 7.82 The hall's kingdom resource bar's boxes (M7's leftovers, `MCL-STUB-206` lifted, 2026-12-22)

- **Read** (`hall_dialog_proc` 0x461AB0's press, 0x461FF6 to 0x462186): the message's item less
  1001 through the table 0x462208: the amounts and the date (1001 to 1008) and the areas (1009 to
  1015), each its pair's long text (`adventure_hints`' second field by `resource_bar_hint_pairs`
  0x642E70, §7.8's) through `message_buffer` into `message_box` 0x4F6570 at (−1, −1) with no
  picture: style 4 for the right button (the message's +0xC bit 0x200), else 1. Nothing after it:
  the procedure returns, no refresh and no hover.
- **Recorded** (`hall-bar` on `rampart-few`, a town the engine begins as the original's; twice, the
  second `ok`): the mercury pressed at 550 (the hover first: its name in the hall's status bar; the
  box's cursor at the press's point), its release the box's, Enter pressed at 800 (the OK's
  pressed frame) and released at 850: the hall the topmost again, the arrow at the mouse. The
  wood's area pressed at 1 000, the mouse moved over the Tavern's slot under the box (its cursor
  follows, the status bar does not), Enter's release at 1 350: **no hover at the close**, the
  status bar keeps "Wood" until the next move. The gold's area held by the right button at 1 500,
  the mouse moved onto the date, the release at 1 800: the hall again **with the hover there**
  ("Date": the screen is the date's own release's at 2 200), the button's message reaching the hall
  after the box as at a window's close by the mouse (§7.67); the date held at 2 000. A town
  screen's own OK box hovers at its close (§7.17). In play a click on the OK is its Enter (as over
  the town), so no hover until the next move. Since T9 the box closes by its OK's click and every
  button up gives the mouse's move after it, so the hover is there at once (§7.89, `hold-list`).
- **The model** (`town::sequence::hall`): `Input::Press` (or a click) on the bar's items shows
  `Screen::popup`, over the hall now too, by `resource_box`; `hall_box` takes every input while it
  shows (Enter the OK, the right button's release the held one, the rest dropped, Escape too: an
  OK alone takes Enter), `hall_box_gone` gives the hall back, the right button's release with its hover. `Kit::compose_hall`
  draws the box over the bar and a building's dialog's place; the cursor hides under the held one
  as under the town's.
- **In play** (`town_play::Hosted::input_of`): the left button over the bar is given at its press
  (`Screen::hall_bar_at`), as the town screen's bar, every other press over the hall at its release.
- **Checked:** `hall-bar` drawn exact (21 screens) and, with `--engine`, exact with play's facts;
  the hall's other sequences the same. `town-build.window.txt` presses the bar twice (an OK box, a
  held one): 42 of 42 frames read back exact.
  Tests: the model's `a_press_on_the_hall_s_kingdom_bar_shows_its_help_box`, play's
  `a_press_on_the_halls_resource_bar_shows_its_box`.
- **Sounds:** the box's OK's press (`button.wav`, the ledger's `button_press` row, `h3_ui::press`);
  the bar's press itself none (areas and texts, no button); no other site in `hall_dialog_proc`
  (`exe.py sounds`).

### 7.83 A build's visit and the harness's heroes with `--engine` (M7's leftovers, `MCL-STUB-207` lifted, 2026-12-22)

The replay with play's facts (`town-frames <id> --engine`) began the situation's engine game
without the garrison hero, a write of the harness into the original's town record no map holds.

- **The heroes staged** (`town_frames::heroes::Staged`): for each town of Red's with a garrison
  hero (the harness's `garrison_hero`, or a hero its walk's `enter` puts in) the engine game's
  setup holds that hero on the town's entrance and the visitor on the tile below it; Red's own
  commands bring them in, `TownHeroChange::Enter`, then the visitor's one step. No engine change:
  a setup has no place for a garrison hero. A visitor on the entrance from the map's start has not
  visited the town in the original when the screen opens, so its step in is the opening's visit
  (a hero's entry's, no `Open` after it); one the harness walked in took its boxes then, its step's
  events are dropped and `Open` follows. In these games alone the heroes' armies and experience
  are the kept part's, as without `--engine` (`kept_setup`: the original's random starting armies).
- **The build's visit** (`Ask::Build`): the build's events give it as play's host does
  (`town_play::levels::visiting` with `Bars::of` the view after it), its level-ups the engine's,
  answered at each OK.
- **The level-ups' draws:** the skills a level offers follow the hero's level seed, a byte the new
  game draws, so the engine's game at its usual seed offers others than the recording. A
  sequence's `engine_seed` (new key, ours alone) is a game's seed whose two heroes draw the
  recorded offers: 11 156 for `hall-build-scholars` and `dungeon-levels` (the same heroes, both at
  level 1), found by trying the seeds from 1 upward on the engine alone.
- **Results** (`h3map.played_town_sequences`): `hall-build-stables`, `hall-build-scholars` and
  `dungeon-levels` exact with play's facts and boxes; so are seven that were expected not to be
  (`castle-panel-hover`, `castle-panel-right`, `castle-split`, `castle-exit`, `castle-visit`,
  `castle-swap`, `hero-right`), their `engine` keys dropped. Two keep "the harness's written
  heroes", each difference the write's own: `castle-space` (the kept part after Space has no
  visitor and no lower bar where the engine's swap has both) and `hero-screen` (the hero screen's
  list still holds the written garrison hero, (675, 202) and (675, 94)). Two unexpected on
  `master` too: `shipyard-poor`, whose
  5 wood are the harness's (the engine's treasury pays: "the harness's written treasury" added);
  `tavern-hire`, a fault of the replay (the kept hired hero, none of the situation's, had no
  name: its type's now).
- **Tests:** `town_frames::heroes`' `a_situations_garrison_hero_and_its_visitor`; the played
  sequences themselves.
- **Sounds:** none (the replay plays none).

### 7.84 The visit's boxes by "human here", and the review of T6e1 and T6e2 (M7's leftovers, 2026-12-22)

**R8 (a)** (§7.63's "Open"). Read again: `town_visit_buildings` 0x5BD8E0 asks
`player_id_is_human_here` 0x4CE970 (both human flags of a player's record: every human of a single
or a hot seat game, this machine's own in a network game) of the **town's owner** for the Mana
Vortex's box (0x5BD952) and of the **hero's owner** for every other (0x5BD9FD, 0x5BDAB1 and the
four after it); no test of the screen's player.

- **Built** (`h3_map_view::town::visit`: `boxes` with a `VisitedTown`): the Vortex's box shows when
  the town's owner sits here (`town_play::levels::here`: a hot seat's humans, else the viewer
  alone), whoever's hero took the points. An own hero's in an ally's town: none where the ally is a
  computer or another machine's (ours showed it), shown where it is a hot seat's human. An ally's
  hero's in the viewer's own town: the engine tells the points to the hero's owner alone, but the
  town's owner its own flag cleared (`TownChanged`'s `buildings.vortex`, TWN-VEW-004), so the box
  shows from that (ours showed none). An `Open` changes nothing else of a town's view; a build's
  flag is compared with the view before it.
- **What the view cannot tell:** an ally's hero's other boxes and its level-up, the original's in a
  hot seat with a human ally: **MCL-Q325** (none shown, as before).
- **The town events' visits** (`town::fired`, a turn's start) by the same rule.
- **Tests:** `tests/town_visit.rs` on the engine's own events (both allied cases), the unit
  tests of `boxes`, play's `an_ally_s_hero_s_vortex_shows_its_box_in_the_viewer_s_town`.

**The review's findings** (T6e1 with T8c, #1741, and T6e2, #1762; each checked against the code and
the original, all confirmed):

- **T6E-1:** the University's student and the Transformer's army read the upper bar's selection by
  the bar alone, a portrait's too (`Screen::upper_chosen`); §7.65's and §7.37's sentences and
  `map.toml`'s two entries corrected.
- **T6E-2:** a tavern's hire ends the split mode (+0x1C4, 0x5D83DE), the selection kept.
- **T6E-3:** the Tavern's Thieves' Guild on another player's turn: the engine answers none, a
  security rule: **MCL-Q326** answered (a) by the user, 2026-12-22: the button disabled then
  (`h3_ui::tavern`), `MCL-STUB-215` lifted; §7.69 and design-m8 §8.25 corrected.
- **T6E-4** (E10 decision 24, the user's; §7.99): the student is a hero of the viewer's own (the engine refuses an
  ally's, E10 decision 24, where the original teaches it); with none left the description's box.
- **T6E-5:** the host notes the mouse for every window it hosts in one place
  (`Hosted::given`), so a right press after a window's close is where the mouse is; the
  University's dialog starts with the click's point (`University::mouse_at`).
- **T6E-6, T6E-7:** the boat's price waits for the ship's show's end though a server's answer comes
  in it (`poll_screen` waits as for a box); a hire's price shows at the close, its panel from the
  dissolve's first step.
- **T6E-8** (recorded since, `tavern-hire-visit`, §7.97): the hired hero's visit's end runs the case's refresh and
  the overdue steps; no hover, as a build's visit's recorded end (§7.59).
- **T6E-9:** Blue's turn in the Tavern's and the Shipyard's play tests is a game of its own (no
  hired visitor, no ship over the dock); the prices' moments tested by the bar's pixels.
- **T6E-10:** the town's boat's price is the rules' (`shipyard::town_price`, `TownParams`'
  `boat_price`); the map's Shipyard's was the engine's offer's already.
- **T6E-11:** the log's line of T6e2 corrected (an empty line).
- **Sounds:** none new (the ledger's rows unchanged).

### 7.85 The Upgrade's offer asked of the engine (M7 R6, 2026-12-22)

The review list's R6 (§7.62; the user, 2026-12-16): the creature dialog's Upgrade on a town's bars
(§7.53, §7.61) was settled by the client over the view with the engine's rule functions; now it is
the engine's own offer. `cross-lane` with the user's consent (2026-12-22): town, server, map-client.

- **The engine** (`h3-game`'s `town/upgrade.rs`): the command and the offer are one derivation:
  `row` (the access and the bar's army, the command's step 2) and `offers` (the stack's targets by
  `h3_towns::upgrade_targets`, each with `h3_towns::upgrade_price` and whether the player's
  treasury holds it, steps 4 and 5); `upgrade` takes the offer that names its target, `offered`
  lists every bar stack's. `h3_game::UpgradeOffer { army, slot, creature, count, target, price,
  payable }`; no refusal, event or state changed.
- **Where it is asked** (*the agent's call*: the town screen's facts, no query of its own):
  `town_screen` gives them as `TownScreenView::upgrades`, on the wire `TownScreen::upgrades`
  (`wire::game::UpgradeOffer`, **protocol v158**), so play asks nothing more: the answer is asked at
  each load and after each command the screen sends (§7.56), the only things that change a bar's
  army or the treasury while it is open. The upper bar's (own town) first, then the visitor's, by
  slot, a specialist's target before the town's.
- **Who sees what:** the asking player's own bars and its own treasury alone: an ally's visit gives
  its visitor's stacks, never the upper bar's; the town's owner nothing of an ally's visitor.
- **The client** (`creature::upgrade(view, (at, army), offers)`): the first offer of the stack
  (the specialist's, as the original's town screen passes the row's hero), `enabled` its
  `payable`; the client's own derivation (the ever-built set, the hero's specialty, the price)
  gone. An offer whose creature or count is not the view's stack's is passed over: a server's
  answer older than the last move, asked again after it, so an Upgrade shows late at worst, never
  a wrong one (no difference to compare: the original asks no server, §7.99).
- **The replay** (`town_frames`): the engine game's offers, payable from the treasury the screen
  shows (the kept one, whose amounts the harness wrote into the original; with `--engine` the
  engine's), as the hall's paid marks are (§7.28).
- **Tests:** `h3-game`'s `town/tests/upgrade/offered.rs`: the offers of each bar with their price,
  payable or not, on another player's turn too, an ally's visit; the property (96 games: random
  armies, treasuries, dwellings, specialist or not, five places of the hero): the command takes
  every offer at a treasury that holds its price, refuses every other bar, slot and creature, and
  the legal listing is the payable offers; `h3-protocol`'s town screen tests; `town_played`'s
  two Upgrade tests on given offers; play's bars' dialogs against the engine
  (`play_s_town_screen_hosts_the_bars_dialogs`).
- **Sounds:** none new (the dialog's and its question's presses, §7.53, §7.63).

### 7.86 The first day's facts told by the engine (M7 R6, 2026-12-22)

The rest of the ask (§7.63's open points; the user's consent also for the adventure and
ai lanes' paths): what the first day's boxes needed of the counts and the marks before them.

- **A town event's creatures** (TWN-EVT-004): `GameEvent::TownCreaturesAdded { player, town, event,
  creature, count }`, one per line, the owner's alone, after the event's builds and before the
  view with the new counts, at every turn start and in the game's start's events (protocol v158;
  a fold of it changes nothing). The count is the dwelling's rise (at the bound of 32 767 what it
  left; the original's box names the event's number: they differ there alone).
- **A day-1 Stables' mark** (TWN-STB-001): the build's turn start keeps, last, what its events'
  visits changed of its players' own heroes' movement and marks (`OwnHeroes::tell`, as after every
  command), so the visitor's box is laid out as a later day's. Nothing is told on a map whose day
  1 fires nothing.
- **The client** (`town::fired`): `of` reads the creatures from the event and needs of the view only
  the towns' names, factions and heroes, which a turn start leaves as they are; so the game's
  start's events are read on the snapshot itself. **`before_start` is gone**, with its TWN-GRO-005
  read again, and with it the first day's dwelling whose base's bit it left built (sub2's queue,
  T8's "Left": the smaller of the brief's two ways, no engine change).
- **Tests:** `h3-towns`' `an_event_s_added_creatures_are_told_by_line_as_the_counts_rose`;
  `h3-game`'s growth and visit tests (the event between `TownEventFired` and the view; day 1's
  start events with the Stables equal to day 2's turn start's); `h3-map`'s turn-start oracle over
  the plans (`check_added`); `town_fired.rs` (the same boxes on the view before and after, day 1's
  as a later day's, the creatures alone); play's two first-day tests now five boxes (the Stables').
- **Sounds:** none new.

### 7.87 The creature dialog's descriptions over the town's bars (M7, the inbox's T6h read-in, 2026-12-22)

M6's T6h (design-m6 §6.49) held the morale's and the luck's text over the creature dialog of the
army dialog, the hero screen and the meeting; the town bars' dialog is the same procedure
(`creature_dialog_proc` 0x5F4850), so nothing new was read or recorded.

- **Built:** a right press over the running creature dialog (`town_play::Over::step`) gives its item's
  text and picture (`Done::Described`, `creature::Open::describe`); `drive` lays it out
  (`crate::creature::popup`) and holds it over the dialog, told to the model as the dialog's
  question is (`Screen::window_asks`: the topmost a message, the creature's idle steps waiting, the
  cursor back after it), no cursor meanwhile; the right button's release or a left one ends it.
  Play's and the replay's one path. A dialog held by the right button has none.
- **`MCL-STUB-126`** kept the recruit dialog's and the Hill Fort's creature dialogs alone; lifted at M6's
  T9 (design-m6 §6.49), a town's hire's cards with them.
- **The combination's question** (the same entry's second point; design-m6 §6.48) needed no change:
  a purchase at a town's Artifact Merchants asks it over the hosted window, its yes assembled once
  OK left the market, the town's facts after it (`market_closed` runs after the window's last
  answer).
- **Tests:** `play/tests/town.rs` `a_creature_dialogs_description_is_held_over_the_town_s_bars`;
  `play/tests/town/market.rs` `a_purchase_that_completes_a_combination_asks_and_assembles_it_at_the_close`
  (the Ring of the Magi); played: `town-dialogs.window.txt` holds the visitor's Angels' morale.
- **Sounds:** none (`message_box` 0x4F6570 and `popup_run_held` play none; no button).

### 7.88 The Artifact Merchants on another player's turn (M7, MCL-Q315 (a), `MCL-STUB-209` lifted, 2026-12-22)

The original's entry to the merchants (0x5D3CDC) tests no turn (design-m8 §8.25, §7.73); ours did
nothing on another player's turn, their stock told only inside the engine's `Decision::Market`. The
user's answer (a), `cross-lane` for the town, adventure and server lanes' paths. Nothing new read
or recorded (no network game under Wine: TRAPS).

- **The engine** (`h3-game`'s `town/market.rs`): `visit_at` is the window `TownCommand::Market` opens
  with the turn not asked (its four tests, the window's hero); the command opens it, and
  `merchants` takes of its view (`GameState::market_view`, the decision's own) the stock with its
  prices and what the hero sells there: `h3_game::MerchantsView { hero, stock, artifacts }`, the
  town screen's (`TownScreenView::merchants`). None where the command would be refused but for the
  turn or its window has no merchants' screen: no visitor of the asker's, no merchants standing,
  another's town, an ally's visitor at an own town (E10 decision 24).
- **The wire:** `TownScreen::merchants` (`wire::game::Merchants`, **protocol v159**), each part mapped
  as the market window's.
- **What is told beside the stock** (*the agent's call*): the prices of the hero's own artifacts,
  so that the window's screen 3 needs no price computed in the client.
- **The client:** the merchants' click on another player's turn asks for the window as on one's own
  (`town::sequence::market`: only the Marketplace's click tests the turn);
  `town_play::market` lays it out from the town screen's answer (`market_play::Place::Waiting`'s
  `merchants`, `h3_map_view::market::waiting` with the screens 0, 1, 2 and 3), its Trade disabled
  on every screen, OK, Enter and Escape its close, nothing sent; `Hosted::cancel` drops it as it
  drops every market. A stock not told for the visitor in the view (a server's answer not come yet)
  opens no window, told in the report: the next click finds it (no original's case, §7.99).
- **Tests:** `h3-game`'s `town/tests/market/told.rs` (a table: two profiles, seven sets of
  buildings, five places of the hero, before and after a purchase: the told equals the decision's
  on the asker's turn and on the next player's, none where the command shows none); `h3-protocol`'s
  town screen's and message tests; `h3-map-view`'s `tests/market.rs`
  (`on_another_players_turn_the_merchants_window_is_the_engine_s_own_read_only`: the told window is
  the decision's field by field) and the model's
  `an_ally_s_marketplace_and_one_on_another_s_turn_open_nothing`; play's
  `on_another_players_turn_the_guild_and_the_merchants_are_read_only` (a fresh game each: the picks
  a purchase and a sale take in one's own turn send nothing; dropped by a kept message) and
  `the_merchants_not_told_open_no_window_on_another_players_turn`.
- **Sounds:** the market window's own (§7.75); nothing more.

### 7.89 The buttons the mouse holds and what a press does at once, read and recorded (M7 T9, items 2 and 3, 2026-12-22)

T9 (the user, 2026-12-22): the review list's known differences made the original's. This part: the
town screen's buttons, boxes, portraits and shows (the queue's items 2 to 6 and 8).

- **A DEF button** (`def_button_message` 0x456190, its loop 0x456338 to 0x456451): the left press on
  it runs a loop of its own until either button is up (messages 0x10, 0x40): `button_press`
  0x456860 (down, its sample, message 0x200/12), a move (4) off it draws it up, back on it presses
  it again with its sample (0x4563A2), everything else is dropped after the mouse manager took it
  (the cursor moves); up while down is its command (0x200/13, or 10 where it closes its dialog),
  else nothing. The dialog's procedure sees none of it: no hover, no frame step, no key.
- **Anything else acts at the press.** `town_screen_proc`'s switch on the 0x200 messages (0x5D3476,
  its table 0x5D4AAC): 12 and 14 (the left press, the right one) the buildings of the view, the
  bars' slots and portraits, the list's slots, the resource bar (0x5D347D); 13 the arrows (0x5D47A9,
  0x5D47DF) and Split (0x5D480E); 10 and 13 with 0x7800 Exit. The hall's slots and the Transformer's
  the same (0x461AB0, `transformer_slot_notify`). Ours took every press but the arrows', the
  slots' and the bar's at its release, which no list named.
- **A box** (`message_box`): its OK, Yes and No are such buttons; a press beside them nothing.
- **After every button up a mouse's move** (`input_mouse_message` 0x4EC290: `SetCapture` at each
  down, `ReleaseCapture` 0x4EC359 at each up, after which the window gets a move at the point): the
  topmost's hover runs at the release's point. Nothing within the item last found (§7.80), so it
  shows after a release away from the pressed item alone.
- **What comes while the loop is held** (a switch's load and fades, a build's show with its wait) is
  queued (64 messages) and taken as it ends: `input_flush` 0x4EC570's callers are the modal loops'
  starts (0x6025E0, 0x60287D), the town screen's opening (0x5C63E4, 0x5C65C0) and none of a
  switch's or a show's. A dialog opened by the queue's first input drops the rest.
- **Recorded** (`clients/map/town/sequences.toml`, `town-frames --only <id>`): `hold-list`
  (`list-five`: an arrow, a box's OK and Exit held off, on, off, released off, clicked), `hold-hall`
  (`castle-hall`: the hall and a slot's dialog at the press, Cancel, Build and the hall's Exit),
  `hold-split` (`castle-heroes`), `hold-smith` and `hold-fort` (a clocked window's Buy, Cancel and
  Exit held over its steps), `hold-transformer`. Seen: the button's state 7 at the press, 6 at the
  move off, 7 at the move on, each in its own millisecond; the town's step due during the hold at the
  release (`hold-list`'s 600: due 750); the status text emptied at a release away (1 450), at the
  hall's too (900, 1 050), HallInfo 9 at the release of the press that opened the hall (450); the
  box gone at its OK's click with the hover where the mouse is (1 150).

### 7.90 The buttons and the boxes built (M7 T9, items 2 and 3, 2026-12-22)

- **The model** (`h3_map_view::town::sequence::held`): `Screen::held` (the item, the mouse over it)
  for the topmost's DEF buttons: a box's, the hall's or its building's dialog's, a window's, the
  panel's (Split, Exit, the list's arrows); `hold` takes the press that puts one down and every
  input until the release; its click is the model's old click (`Input::Click`, still one
  millisecond's press and release, now with its sample). `Input::Press` elsewhere acts at once,
  `Input::Release` elsewhere nothing but the move after it (`Screen::mouse_at`). Held: the frame
  steps, the fort's and the Blacksmith's clocks, `next_due` and the switches wait.
  `Screen::ask` asks at the press or at the button's click; `Screen::let_go` lifts a button whose
  click the engine refused (Buy, Build), a key's too.
- **A box's buttons** are where its pictures' sizes put them, so the host lays them out:
  `Screen::box_asked`, `Screen::give_box` (`Kit::popup_buttons`), for play and the replay.
- **The queue:** `Screen::holds`, `frees_at`, `covered`, `late`; play keeps the events
  (`Hosted::queued`, each with the mouse then), the replay the inputs, given at the end up to the
  next one that holds the loop.
- **Play:** the window's left button's press and release passed as they come; `Hosted`'s own press,
  its question's keys, `Screen::down`, `hall_bar_at` and `offer_released` gone. A hall's click
  waiting for a server's offer survives its release.
- **Tests:** `town/sequence/tests.rs` `a_button_the_mouse_holds_follows_it_and_clicks_at_a_release_over_it`,
  `the_mouse_takes_an_ok_box_by_its_ok_alone`, `what_comes_during_a_switch_waits_for_its_end`;
  `hall/tests.rs` `the_hall_s_buttons_follow_the_mouse_that_holds_them`; `services/tests.rs`
  `a_window_s_button_the_mouse_holds_holds_its_clock`; `windows/tests.rs`
  `the_books_offer_released_away_from_its_button_does_nothing`; play's
  `what_comes_during_a_switch_is_taken_at_its_end`,
  `a_press_on_the_halls_resource_bar_shows_its_box`.
- **Sounds:** `button_press` 0x4568B8 (built; its volume §7.102's).

### 7.91 A show's wait for its sample, the Transformer's sound cut (M7 T9, items 5 and 6, 2026-12-22)

- **Read:** `wait_for_sample` 0x59A4C0 with -1: until Miles says the sample is done, at most 4 000 ms
  of the game clock from its call, then the sample ended; at once without a handle, with the sound
  off (0x699290) or without a driver (+0x3C). With a volume setting of 0 no sample is started at all
  (`play_sample` returns no handle at 0x59A24B; read again at the merge with M6's T9: the silent start at
  0x59A372 is past that test), so nothing is waited for. Its callers here: `town_screen_show_build` after the flash
  (0x5D6E6A; the ship's show is the same function), `town_tavern_click` after the dissolve
  (0x5D843C), before the hired hero's visit. The flash's own end draws first (0x5D6A00 to 0x5D6A70:
  the outline's colour back, the building still hovered), so that is what stands during the wait;
  the hover's end, the panel and the list follow it (0x5D6E79).
- **Read:** the Transformer's conversions each keep their WAV (+0x15C's vector); its destructor
  (`transformer_dialog_destroy` 0x565F60) stops each (`stop_sample` 0x599E80, 0x565FB7). Their
  category 0 has one handle, so a conversion's sound also ends the one before.
- **Built** (here and by M6's T9 at once, one since the merge: design-m6 §6.62): `Screen::sample_heard` (play: the
  decoded WAV's length where it is heard, `window::waited`; none without sound, as the recordings run), the show's end
  at its sample's end (`Show::steps`, `Screen::show_end`, `sample_waits`, `show_ended`; the hire's too), at the
  focus's loss before it. `buildtwn` lasts 2.4 s, so a build's show ends about 1.2 s later
  than before, its input queued meanwhile (§7.89). `Screen::ended`, `Dialog::ended`,
  `Cue::EffectEnd`: the conversions' sound cut at the next Convert, at the dialog's end and at the
  screen's.
- **Not compared with sound:** the recordings run silent; the wait is the code's (seen once in play
  with sound: the log).
- **Tests:** `hall/tests.rs` `a_build_s_show_waits_for_its_sample_s_end`,
  `a_tavern_s_hire_waits_for_its_sample_s_end`; `services/tests.rs`
  `convert_plays_the_last_changed_stack_s_death_sound`.
- **Sounds:** `town_screen_show_build` 0x5D6D35, 0x5D6E19, `town_tavern_click` 0x5D83D1 and
  `transformer_convert` 0x566CE9, their ends now the original's.

### 7.92 The bars' portraits, the split mode's item, what T9's press leaves (M7 T9, items 4 and 8, 2026-12-22)

- **The bars' portraits** (item 4): the original's bars take the hero's own portrait (the record's
  +0x34, `garrison_interface_create` 0x5A9D20 from 0x5D8398), a map's repainted one too;
  `town::played::hero` now the view's looks' (`GameObservation::hero_looks`), as every other window
  (MCL-Q61 (a)).
- **The split mode after a switch** (item 8): gone. The list's item was a select after a switch in
  the mode drawing the frame of its place alone (0x5D4C79) where ours drew the split frames; since
  MCL-Q321 (a) (§7.78) the mode ends at every load, so no select runs in it (the original ends the
  game there).
- **A new game's town list** (the queue's item 12, MCL-Q38 (a)). **Read:** `setup_towns` 0x4CAA70 walks
  the map level by level, row by row, column by column (0x4CABDD, 0x4CABF6, 0x4CAC03 to 0x4CADF5) and
  sets up each town at its entrance's tile (class 98 or 77 with the entrance's bit 0x10, 0x4CAC3C):
  `town_setup` 0x5C0670 calls `town_change_owner` 0x4C61E0, which writes the town at the end of its
  owner's list (+0x40 + the count +0x3E, 0x4C6414 to 0x4C642E). So the list is by the entrances'
  tiles, whatever the map's order: Hoard's Red has its Fortress (the map's 9) before its Castle (3).
  The main town plays no part. Recorded so wherever a map's order is another (the kept live parts):
  `start-hoard` [9, 3], `seat-defend-town` [1, 0] (rows 20, 6), `cast-portal-list` [0, 2, 1] (rows 15,
  26, 20). **Built:** `h3_map_view::engine::viewer_towns` (the level, the row, the
  column of the anchor, every town's entrance lying two tiles left of it), the one list of the
  panels, the hover, the town screen and play's own towns; no engine change. The sequences' reason
  "MCL-Q38's list order" is gone (`castle-hall`'s Ashford was the original's second for this); what is
  left there is the treasury the harness writes (the resource bar and the hall's marks by it, no
  other pixel).
  **Since 2026-12-28 the engine's** (TWN-LST-001, the town lane; `MCL-STUB-216` lifted): the view
  tells the viewer's list (`GameObservation::town_list`, protocol v169), a town taken later last
  until its end; `viewer_towns` reads it.

### 7.93 An ally's hero on the town's bars (M7 T9, item 9, 2026-12-22)

The user's decision of 2026-12-22 (M7's known differences built like the original) is the consent for
this `cross-lane` work (town, adventure, server). Until here an ally's hero's portrait opened nothing
and its stacks' dialogs did not lay out (§7.30, its details not on the wire), and an ally's garrison
hero was not even shown at a visit (the upper bar's crest over his army). **The audit's sentence, that
the portrait of an ally's hero, visiting or in the garrison, opens his hero screen, holds for the
garrison hero alone:** found by the first recording, then read.

- **Read** (`town_screen_hover` 0x5C77A0's bars, 0x5C797E to 0x5C7BA0; `map.toml`): the owner tests
  §7.30 and §7.50 had not seen are in the callers. **The lower portrait** goes to `town_hero_hover`
  (mode 4 and the moves) only where the lower bar's owner (+0x28) is the viewing player (0x5C7A83);
  else its select again, with its text ("Select … (visiting)"). **The upper** has no such test
  (0x5C797E). **A slot** goes to `town_garrison_hover` only where the selected bar's owner is the
  current player (0x5C7A5E, 0x5C7B53), else to `town_garrison_hover_other`'s select. So an ally's
  **visitor** of one's own town is only ever selected, portrait and stacks; the right presses
  (`town_screen_bars_right` 0x5D4060, no owner test) hold his quick view and his stacks' dialogs with
  the hero and the town. An ally's **garrison hero**, at a visit of his town, opens his hero screen
  from his portrait (mode 4, 0x5D4F0B). That screen (`hero_screen_show` 0x4E1800, `hero_screen_proc`)
  reads the hero's owner twice, for the crest (0x4E1EF4) and whose quests the Quest Log opens
  (0x4DD5BB), and otherwise tests the current player alone (`player_is_human_both`: 0x4DDEDA,
  0x4DE162, 0x4E2107), the view-only global 0x6AA9D8 being 0 on the town screen: it shows of an
  ally's hero all it shows of an own one, with the screen player's own kingdom list and **no frame on
  its rows** (the hero's place −1: `hero_screen_list_slot` 0x4E1695 shows item 138 at that place
  alone), and lets the current player **change** him: **MCL-Q330**, answered (a): not here (§7.105).
- **Corrected with it:** the list's frame of one's **own** garrison hero, gone in by play and so out of
  the list, hidden too (§7.52's `hero-screen` had it at the first row: that hero is the harness's
  write, still listed there); `garrison-hero-screen` (`castle-pair`) records it. `hero::Screen::place`
  is an option now, in place of the tavern's own view-only flag.
- **Recorded** (`castle-ally`, `castle-ally-garrison`; twice each, the second as the first: 158 and 994
  lines): `ally-hero` (Blue's Knight on
  Red's Castle's entrance: portrait and stack clicked twice each, nothing; the quick view and a
  stack's dialog held, in Blue's colours) and `ally-garrison` (the same hero written by the harness into
  Red's town's record, since no play puts him there and the harness opens Red's towns alone: his hero
  screen from the upper portrait, a stack held in it, his quick view).
- **Told** (TWN-VEW-009, protocol **v165**): with the town screen's asked facts
  (`GameQuery::TownScreen`), to whoever may open that town's screen (`command::access`), each ally's
  hero by his bar (`h3_game::AllyHeroView`, `wire::game::AllyHero`): his army by slot; **a visitor**
  (`AllySeen::Visitor`) his stacks' numbers with the hero and the town (the engine's,
  `facts::stacks_in_town`) and whether the guild offers him a book (§7.94), nothing else: his quick
  view is on the wire already (`HeroInfo::quick`, E12 T32); **a garrison hero** (`AllySeen::Held`) what
  his hero screen shows: level, experience, secondary skills, worn and carried artifacts, spell
  points, `HeroFacts` as his owner's, the Alliance's flag, formation, tactics flag. **Not told**, for
  no screen shows them: the levels last offered, the base primary skills, the spells (the book is a
  question of its own: `GameQuery::Book` answers for such a garrison hero too,
  `town::screen::shown_ally`). At the ask alone (each load of the screen, each command sent from it):
  nothing kept, no event, no change of the state's hash. M6's open meeting tells an ally's hero its
  own way (GAM-TEM-003, `MeetingPartSeen`), its network trade too (`map-client/e24-m6-t9-network`,
  GAM-TEM-005: read; no fact is told twice by one path).
- **The model** (`h3_map_view::town::sequence`): `portrait_hover` and `bar_hover` with the two owner
  tests above.
- **The view** (`town::played::with_allies`, `lay_in`): a copy of the observation with the told heroes
  laid in, for the bars and their dialogs alone: an ally's garrison hero among the garrison heroes,
  its owner its town's, so the upper bar shows him (`played::heroes`) and `hero::of`, `hero::quick`
  and the creature dialog read him as an own one; a visitor his army and the answer's numbers (his
  details none, so `creature::of` adds the town's no second time), his quick view the view's own (a
  Disguise's stacks: `hero_displayed_army`). The dialogs in the hero's owner's colours (0x5F3CE6; the
  meeting's `ally-rpress-army`).
- **Play:** `hero_play::HeroScreen::open_told` with what the town's answer tells; every change
  disabled as the original's own on another player's turn (`hero::Screen::waiting`, 0x4E2107): the
  engine refuses each one (GAM-TEM-003, GAM-MAN-001). Its boxes, held dialogs, the Spell Book and the
  list's rows (the viewer's own heroes' screens) as ever. A server's answer not come yet: an ally's
  garrison hero is not shown and a visitor's stack's dialog not laid out until it came (asked at the
  opening).
- **`docs/06-security.md`**, for a `shared/` pull request (in "The town screen's facts are asked",
  after the merchants' sentence): *"Its allies' heroes (E24 M7 T9, TWN-VEW-009), as the original's
  town screen shows them: of an ally's visitor of the asking player's own town its army by slot, its
  stacks' numbers with the hero and the town and whether the guild offers it a spell book, never its
  artifacts, skills, experience or spells; of an ally's garrison hero, while a hero of the asking
  player's visits its town, what its hero screen shows: its level, experience, secondary skills,
  artifacts worn and carried, spell points, facts, army, formation and tactics flag, and its spells
  as the answer to `GameQuery::Book`; never the levels last offered nor the base primary skills.
  Nothing of a hero of another team, and nothing once the hero or the asking player's right to the
  screen is gone. No event follows it, and no command changes it (`AllyHero`, `NotYourHero`)."*
- **Left:** `MCL-STUB-220` (the Quest Log of an ally's garrison hero: the ally's quests, MCL-Q331 (b),
  with `MCL-STUB-103`). The changes the original's screen takes are none of it: MCL-Q330 (a),
  `MCL-QUIRK-200` (`MCL-STUB-221` lifted, §7.105).
- **Sounds:** the hero screen's and the held boxes' own (`h3-ui`'s press sample; §7.52); nothing more.

### 7.94 The guild's spell book offered to an ally's hero (M7 T9, item 10, 2026-12-22)

- **Read** (`mage_guild_open` 0x5CE560 to 0x5CE6F9 again): the visitor, else the garrison hero; no
  book (`hero_has_artifact`); the current player human here; its own gold (0x5CE64F: 500) or
  GENRLTXT 214; GENRLTXT 215, Yes: the book the hero's, 500 gold the **current player's** (0x5CE6EA).
  No owner test: an ally's visitor of the player's own town is asked for too.
- **Recorded:** `ally-book` (twice, 334 lines; the guild's spells its still `castle-ally`, twice): the
  question, Yes, Red's gold 500 less, the guild.
- **The engine** had it: `TownCommand::BuySpellBook` sells to the visitor, any player's, for the
  town's owner's gold (TWN-GLD-007), listed so; a test of an ally's visitor added. An ally's **town**
  sells its visitor nothing (R1, the user, 2026-12-16).
- **The view:** `played::book_offer` takes for an ally's visitor what the town's answer tells
  (`AllySeen::Visitor`'s `book`, §7.93); before the answer came no offer.
- **Sounds:** the question's and the guild's own (§7.35).

### 7.95 A visit's boxes to the player they are for (M7 T9, item 11; MCL-Q325 (b), 2026-12-22)

§7.84's reading: every box of `town_visit_buildings` 0x5BD8E0 but the Vortex's, and the Academy's
level-up, go to the hero's owner human here (`player_id_is_human_here` 0x4CE970): in a hot seat
another human's too, in the viewer's turn.

- **Built:** `Session::lent(hero)`: a hot seat's host holds every seat, so it lends the events the
  hero's owner's own seat was told of the viewer's last command (`hot_seat::Seats::since_command`:
  each seat's frames since the last command any seat gave) and that seat's view; none for a computer's
  hero, and **never over a server** (`Seats::online`: a client holds its own seat's frames alone).
  `town_play::levels::visiting` adds the lent changes and marks that name the hero to the viewer's
  events, so the boxes come in the original's order; the hero's level-ups are laid out from the lent
  view in its owner's colours and answered through its seat (`Session::answer`, as a two humans'
  battle's defender's since E24 M5 T9b). At the opening, a build, a hire and the Castle Gate's arrival.
- **`Seats::held`** names, of two level-ups open at once, the one the game waits for (its seat alone is
  told its legal commands): a garrison hero's of the viewer's and its ally's visitor's from one build.
- **Built since:** a town event's building's visit at a turn's start (`MCL-STUB-219`: E24 L11, design-last
  §9.118).
- **Sounds:** the boxes' and the level-up's own (`nwherolv`, §7.63).

### 7.96 Checked (M7 T9, items 9 to 11, 2026-12-23)

- **The replay** (`town_frames`): the kept parts' own mode tells an ally's visitor from the situation
  (`heroes::ally_on`), lays the harness's written ally into the view as its own player's view holds it
  (`heroes::Written`), takes a garrison hero gone in by play out of the kingdom's list
  (`heroes::entered`) and names what a hero screen's press holds in the timeline's `top`, the mouse
  hidden under it.
- **Against the recordings:** each recorded twice, the second run as the first; ours drawn exact:
  `ally-hero` 29 of 29 screens, `ally-garrison` 23 of 23, `ally-book` 12 of 12, `garrison-hero-screen`
  11 of 11; with play's facts (`--engine`) all exact but `ally-garrison`, whose hero no play puts there
  (`the harness's written heroes`). Every town sequence after it: 88 drawn exact and as before; with
  play's facts 69 exact, 19 for their known reasons, none else.
- **In play** (`h3play.py`, `--humans 0,1`): `town-allies` (`allies-play`): the Stables' box of Blue's
  hero in Red's turn, the visitor selected alone, its quick view and a stack's dialog held, the book
  for Red's 500 gold, the guild again without an offer: 42 of 42 frames read back exact, 51 of 51 as
  composed afresh, 44 of 44 changes as the headless loop's. `town-ally-garrison`
  (`ally-garrison-play`): Blue's Cleric into Elmwood's garrison in Blue's turn, Red's hero in on day 2,
  the Cleric's hero screen, a stack held in it, its Spell Book, its quick view and a stack's dialog on
  the bar: 113 of 113 read back over the three turns, 140 of 140 afresh, 114 of 114 headless; six
  commands, none from the ally's screen.
- **Tests:** the engine's `town/tests/screen/ally.rs` (who is told what, in which town, while whose hero
  stands there; the town's morale and luck in a visitor's numbers) and `tests/book.rs` (the owner's
  gold); the wire's round trip and mapping; the view's `tests/hero.rs`, `tests/town_played.rs` and the
  model's owner tests; play's `play/tests/town/ally.rs` (the visitor selected alone; the garrison
  hero's screen without a command; the engine's refusal of a management; the book bought once; the
  boxes and the level-up of a human ally, none of a computer's).

### 7.97 What M7 had never compared (M7 T9, 2026-12-22)

The audit's table (d) for M7 (`docs/lanes/map-client/QUEUE-ARCHIVE.md`, T9): each settled in the
executable, or recorded where a reading leaves a doubt (§7.100), then ours made the same.

- **A new game with no hero** (7-3): `player_record_reset` 0x4B9E34 leaves the selected town 0, an
  index of the **game's** towns; the start selects a hero alone (0x40778C), so with none that town is
  the selection. Ours the player's own first: the same where the first town is its own; another
  owner's is a slip that shows an enemy's town: **MCL-Q334**, answered (a): as built (`MCL-QUIRK-201`).
- **The town's luck and buildings on the bars' dialogs** (7-19, `h3_map_view::creature`):
  `stack_base_luck` 0x44B2EB returns 0 for a hero with the Hourglass of the Evil Hour **before** the
  hero's and the town's luck; ours added the Fountain of Fortune's +2: 0 now. Found beside it, both
  wrong before: the town's **own** garrison has the Fountain's +2 too (ours 0), and the held
  descriptions name the Tavern, the Brotherhood of the Sword and the Fountain
  (`creature_dialog_create` passes the town to 0x44B960 and 0x44C1C0, 0x5F3F36 and 0x5F4015), as a
  siege's do for its defender (`town_siege`, `siege_buildings`). `rampart-luck`.
- **A held window's close with a stack selected** (7-19): 0x5D4060 to 0x5D41FB writes neither the
  selection nor the bars; kept, as ours. `rampart-luck` at 1 450.
- **Two level-ups in a row** (7-19): the map's recorded `level-up-twice` builds the second in the
  millisecond the first closes; the town's come from the same loop (`hero_level_up` 0x4DAA56): the
  same.
- **The Dismiss disabled on another player's turn** (7-19): `creature_dialog_run` 0x5F4806 disables it
  by `dialog_item_enable` (state 0x20), which `dialog_item_message` sets **without a draw**
  (0x5FE588); only the constructor's state 8 for an Upgrade past the treasury (0x5F41E8) is drawn
  before the dialog shows and stays after it. Ours left the Dismiss too: gone
  (`creature::Open::poor`, `town_play::remnant`). The price's treasury there: **MCL-Q335**, answered
  (a): the asker's own (`MCL-QUIRK-202`).
- **The panel's picture after a change that follows a build** (7-31): item 150 has one writer after
  the dialog's creation, `town_screen_load` 0x5C69FA: it stays until the next load, as ours.
- **A garrison hero in the hero screen's list** (7-33): `hero_screen_refresh` 0x4E1BC5 hides the frame
  138 first and only the row of the hero's place shows it again (0x4E1699): in no row there is **no
  frame**; ours drew it on the first row (`hero::Screen::place` none now; an ally's met hero's
  likewise).
- **A hired hero's visit** (7-4): after the lower bar's dissolve its box, at the close the refresh and
  the step overdue, **no hover** (the status bar keeps the Tavern's hover to the next move): as ours
  modelled it from a build's. The replay now shows it from its engine's events, as play
  (`tavern-hire-visit`).
- **The Blacksmith's keys** (7-25): Buy's hotkey is Enter (0x1C, 0x5D1814) and Cancel's Escape (1,
  0x5D1869), each a DEF button's: down at the key, its command at the release, none while disabled
  (`def_button_message`): the same.
- **A right press on the Transformer's buttons** (7-25): the button's text held, centred
  (`transformer_convert` 0x566C37: style 4 at (−1, −1)), on a **disabled** button too
  (`def_button_message` 0x4567AD tests only that it shows): ours passed a disabled one over
  (`Transformer::button_under` now). `transformer-right`.
- **The creature type's dialog modal** (7-25, a left press on the selected stack): the creature
  dialog's procedure (its vtable, 0x5F42A3) run by `creature_dialog_run`: the frames' deadline
  100 ms on from its opening, its creature stepping, the selection kept after it. Ours had no clock:
  now as the creature dialog's (`Window::Type`). `transformer-right`.
- **The mouse moved in a switch** (7-30): each message waits in the input queue (`town_screen_load`
  flushes none) and is taken as the switch ends, after the hover at −1 and the step due; ours kept the
  point alone. Now one queue with the other inputs of a switch or a show (§7.89), each message in its
  order: the host keeps them (`Hosted::queued`, the replay's `queued`), the cursor alone follows
  the mouse meanwhile (`Screen::mouse_now`), and `Screen::late` takes each at the end with the mouse
  where it is by then. A key under a held arrow is dropped, as ours. `list-arrow-switch`.
- **The hall's held popup in motion, its building's dialog's keys** (7-29): the popup stays as it is
  while the mouse moves under it, the hall again at the release with the hover at the mouse; Escape
  and Enter down their button at the key, Cancel and Build at the release: the same. `build-keys`.
- **The hover at a build's show's end after a visit's boxes** (7-24): a move during the dissolve hovers
  at its end, a mouse that stayed under the boxes not (`hall-build-stables`): the same. `build-keys`.
- **Sounds:** none new: the dialogs' presses are §7.54's and §7.63's.

### 7.98 The hero a Castle Gate sent, on the map after the close (M7 T9, `MCL-STUB-212` narrowed, 2026-12-22; lifted at E24 L11, design-last §9.118)

- **Read:** `hero_relocate` with its flags clear keeps the hero's destination (+0x35) and selects it
  with `hero_select`'s last flag clear: no button drawn, no path made, no terrain's music, the ambient
  sounds alone (0x417EDF, 0x417F64, 0x418117, 0x4180FF). At the close the town screen's visitor is
  chosen with the flag set (0x417B5B on): the buttons drawn, the path made again from +0x35
  (0x417FD5, 0x417FE2).
- **Built** (`timeline`): the sent hero's destination (`Loop::destinations`: of the path shown, or of
  the one its choice kept) laid again from where it stands when the close chooses it
  (`Loop::lay`, the host's reach there: asked at the close, the loop run again with it); none where
  it leads there no more. With no visitor in the town shown last (`TownAfter::unshown`,
  `Hosted::sent_alone`) the hero is chosen as the gate left it (`Loop::choose_unshown`): Sleep and
  Cast a Spell drawn disabled where a town was selected at the opening (`Buttons::off`), until the
  next choice; no path; no terrain's music.
- **Left** (`MCL-STUB-212`): in that second case a path shown at the opening (the town opened again by
  Space) keeps its arrows on the map in the original; ours clears them.
- **Tests:** the loop's `a_hero_the_castle_gate_sent_has_its_path_laid_again_to_its_destination` and
  `a_hero_the_castle_gate_alone_selected_is_shown_with_the_buttons_as_they_were`.
- **Sounds:** the terrain's music only by a choice, as above; nothing else.

### 7.99 The provisional calls of 2026-12-22 settled (M7 T9)

What the review list's bullets and §7.73 to §7.88 had marked *provisional*, each by what it is:

| Call | The original | Ours |
|---|---|---|
| An ally's visitor at an own town: the merchants, the guild, the University (§7.73, §7.84) | served, its owner no matter | refused: **the user's** (E10 decision 24, 2026-11-30: it could be robbed) |
| An ally's visitor at the Castle Gate (§7.81) | sent | sent in the original's profile; under `strict-fixed` the no-visitor box: **the user's** (`TWN-QUIRK-29`, E09 decision 279) |
| A garrison hero with `visitor_only_trades` off (§7.77) | the box | the box in the original's profile; the flag off is no original's |
| A school the scenario bans at a waiting University (§7.72) | offered and taught | offered, as the engine in the original's profile (`TWN-QUIRK-16`) |
| Split's mode at a change of town (§7.78) | a crash | the mode ended: **the user's** (MCL-Q321 (a)) |
| The sent hero's path and buttons (§7.81) | §7.98 | built (its last case since E24 L11, design-last §9.118) |
| A hired hero's visit's end (§7.71, §7.84) | the refresh, the overdue step, no hover | the same (§7.97, `tavern-hire-visit`) |
| No hover after a hall's OK by a click (§7.82) | a click's release hovers | the same (§7.89, `hold-list`) |
| An older answer's Upgrade offer, a stock not told yet (§7.85, §7.88) | no server, nothing late | late at worst, never wrong: no difference to compare |
| The Transformer's army (§7.73's rule) | the bar's, whoever's | the viewer's own (E10 decision 24); an ally's hero shown in a bar (T9's item 9) changes nothing here |

### 7.100 What T9 recorded (M7 T9, 2026-12-22)

Two situations (`rampart-luck`: the Tavern and the Fountain of Fortune, a garrison, a visitor with the
Hourglass; `castle-tavern-visit`: `castle-tavern` with the Stables) and five sequences on them and on
kept ones, each recorded twice (`list-arrow-switch`'s hover comes at the switch's end in one run and a
millisecond later in the other, as an input is delivered: TRAPS; the first kept):

| Sequence | Situation | What it settles | Ours |
|---|---|---|---|
| `build-keys` | `hall-build-stables` | 7-24, 7-29: a held popup in motion, Escape, Enter, a move during the dissolve | exact, 39 screens, as built |
| `transformer-right` | `necropolis-transformer` | 7-25: Convert held right while disabled, the modal type dialog's steps, Escape nothing | exact, 18 screens, after two fixes |
| `rampart-luck` | `rampart-luck` | 7-19: the garrison's luck +2, both descriptions, the Hourglass's 0, the selection after a held window | exact, 33 screens, after three fixes |
| `list-arrow-switch` | `list-five` | 7-30: Up under the held up arrow, the mouse moved in a switch | exact, 20 screens, after a switch's moves were taken |
| `tavern-hire-visit` | `castle-tavern-visit` | 7-4: the visit's box after a hire, its end | exact, 24 screens, as built |

- **Found on the way** (no item of the audit's): a held description over the creature dialog comes
  after the mouse's move to its item, so the default cursor's frame 1 and the status line stay after
  it (`Over::step_child`'s right press hovers first).
- **Not recorded, settled by the code:** a new game without a hero, the disabled Dismiss on another
  player's turn (no network game under Wine: TRAPS), the garrison hero's list frame, the panel's
  picture, the Blacksmith's keys, two level-ups in a row (the map's recording).

### 7.101 The steps the play games took (M7 T9, 2026-12-22)

What only unit tests covered of the user's answers of 2026-12-22, a step in a play game each (release
build, read back exact):

- **A Conflux's button to its merchants** (MCL-Q314 (b)): `town-university.window.txt`, on the new play
  situation `conflux-play` (`conflux-university` with the Marketplace and the Artifact Merchants: the
  recording's own town unchanged): the merchants, their button to screen 0, screen 0's back to them,
  OK: 42 of 42 frames.
- **The town list's frame on the town shown after a Castle Gate** (MCL-Q320 (b)):
  `town-gate.window.txt`: Down from Briarwood shows Coldpeak, Up Briarwood again (the original would
  step from the town left), then on to Elmgrave as before: 75 of 75, six commands.
- `town-dialogs.window.txt` again (the remnant, the descriptions): 42 of 42.

### 7.102 The press's volume and the terrain's track at a walk's end (M7 T9, items 1 and 7, 2026-12-23)

Two known differences of §7.63 built as the original's; both read in the executable, nothing
recorded (the recordings hold a sample's length and time, neither its volume nor the music).

- **The press's volume, read:** a sample's own volume is its WAV object's +0x2C, which `play_sample`
  0x59A210 gives Miles through the setting (`sound_volume`). The file loads at 127
  (`wav_object_load` 0x55C48A, 0x55C6DC). Four kinds of site write it afterwards: `button_press`
  (0x45688F) and the two option dialogs' boxes (0x5B36C7, 0x46FDE7), all on `button_sample`, 0x40;
  the battle's stacks (0x43DCEB, 0x40); the map's ambient loops (0x418D34, by distance). So of all
  the map and its dialogs play once **only the press has one**: `buildtwn`, `nwherolv`, the
  Transformer's death sounds (`transformer_convert` loads and plays them as they are), the chat's,
  the visits' and the pickups' sound at 127, as ours did.
- **Built:** `h3_ui::press::VOLUME` (64) and `volume(name)`; `h3_map_view::sound::Cue::Effect` carries
  `name` and `volume`, `Cue::effect(name)` with the name's own (a dialog tells its samples by name:
  `Dialog::sounds` as it was), the panels' and boxes' press (`Sound::press`) always at 64;
  `audio::Player` plays it through the setting as the loops' (64 at 9, 38 at 5). A report's and a
  cue file's line stays `<ms> effect <name>`.
- **The terrain's track, read again** (`hero_move_loop` 0x4080D2 to 0x408153; one path, no jump past
  it once the walk began): the walk's end, `visit_and_update` 0x4080E9 of the object the last step
  gave, the mouse, then `music_track_play` of +0x58's track. The visit is a call that returns when
  all of it is over: `town_visit`'s town screen, a dialog or a box of its own loop, a battle and the
  map's return from it. So **the request follows every visit**, whatever it opens. A key's step
  (`adventure_key_down`) has it the other way: 0x40908D, then the visit at 0x4090A9; only what
  `hero_move_step` runs itself comes before it: an event (`event_fire`, 0x481741) and a monster's
  zone (`after_step_guard_check`, 0x48169D). Space's visit (0x408E65) asks nothing.
- **What it changes to the ear:** only where another track than the terrain's plays over the map: a
  town's after its screen (§7.63). A click's walk to a chest, a shrine, a monster, a dwelling then
  keeps the town's track under the visit's boxes and windows and up to its battle; the terrain's
  comes as the last closes. A key's visit from beside asked after it in ours: now before.
- **Built:** `timeline.rs`: `Due` (the request still to come: after a visit, after its battle),
  `Loop::before_visit` (a key's step asks, a click's walk owes it), `Loop::walk_end_music` at every
  end of a visit (nothing visited, the last box or window closed, a town screen's close, a
  dissolve, the level-ups, the return from a battle, a lost hero's next choice, a landing), which
  E24 M5 T6a's `music_again` did after a battle alone.
- **T8c's case holds** (§7.64): a walked-in town asks where its screen closes, as before (the visit's
  end), and `Cue::Again` still goes through the original's drop (`audio::repeated`): a close within
  the map's track's fade leaves the town's playing.
- **The ledger:** 0x40872B is no walk's end but `shipyard_use_case`'s (a Shipyard used from the map):
  `MCL-STUB-135`, not built.
- **Tests:** `h3-ui` `the_press_alone_has_a_volume_of_its_own`; `sound/tests.rs`
  `a_buttons_press_and_its_sound`; `audio.rs` `the_volumes_follow_the_settings`;
  `timeline/tests/walk_music.rs` (a click's walk with boxes, told again, from beside, a battle, no
  step paid; a key's step before its visit, after an event and a zone's offer; a boat boarded and
  left); T8b's and T8c's as they were.
- **Sounds:** `button_press` 0x4568B8 (its volume), `hero_move_loop` 0x408153, `adventure_key_down`
  0x40908D; no new sample.

### 7.103 The split dialog's typed digits (M7 T9, found at the join, 2026-12-23)

- **Read:** `town_garrison_click` calls `split_dialog` 0x449E90 (0x5D4FB5), the one dialog of the hero
  screen (0x4DDB72) and the exchange (0x5AF57A); every key `edit_key` takes in the focused amount is
  read, held to the stack and written to both (`split_dialog_proc` 0x44A180, design-m6 §6.2). Ours over
  the town's bars took the arrows, the bar, Enter and Escape alone.
- **Built** (`town_play::Hosted::split_typed`): a typed character and Backspace go to the split dialog
  over the screen as over M6's dialogs (`h3_ui::split::Open::typed`, `key`); `Dialog::types` asks the
  window's text input while it shows. No recording: the dialog and its edits are M6's.
- **Test:** play's `the_town_s_split_dialog_takes_typed_digits`; `town-bars.window.txt` types one amount.
- **Sounds:** none (`edit_key` plays none).

### 7.104 The Thieves' Guild's line of a computer (M7 T9, item 13; MCL-Q310, `TWN-STUB-18` lifted, 2026-12-23)

- **Read** (`thieves_guild_fill` 0x5DE77E to 0x5DE80C; E31 T7f4 read the same): from a count of 3 every
  column of a player in the game gets the line `player_tactic_names` 0x6A7794 by its record's +0x34,
  ArrayTxt 169 Warrior, 170 Builder, 171 Explorer, 172 Human, in smalfont.fnt centred; a column
  without a best hero too (0x5DE1C1 jumps there). The human flag is not asked: the new game draws a
  computer's kind (GAM-SET-005) and a seat taken over keeps it.
- **A map's own style:** since E31 T7f6 (AI-Q104, `ADV-QUIRK-95`) the AI tactic a map's editor set for a
  colour is its computer's kind, where the original reads it and draws all the same; the window
  shows what the engine tells, so such a map's style. The engine makes the draw and drops it, and
  the situations' maps set none: the stills' seeds below stand.
- **Built:** `town::thieves::Column::kind` is the wire's `GuildPlayer::kind` (protocol v164), its line
  `map.town.thieves-tactic` by the kind; the view's human mark and `Tactic` are gone. Every way in
  draws it, the facts being one function's (`thieves_play::facts`): a Den's window over the map, the
  map Tavern's and the town's Tavern's button, the town sequences' replay. Play's report names the
  kinds beside the level.
- **Compared with the engine's guild:** the twelve stills of §7.42 (all three words among them) took
  the original's kept guild until now, but for the map Tavern's; each is drawn from the engine's now
  (`thieves_window::engine_facts`), the situation begun as the original's single game
  (`creature::single`: a map's import seats a human wherever one may play, so every column would have
  said Human) under an `engine_seed` whose draws are the original's. Everything the engine tells is
  the original's: heroes, skills, kinds, creatures, every place; `den-eight`'s gold row alone is the
  kept part's (`drawn_rows`: no seed searched repeats seven kinds and seven bonuses).
- **Not in a town sequence:** the replay's engine game still seats every colour a human (its seats
  move the setup's stream, which the offers and the stock the harness wrote come from), so a sequence
  that opened the guild from level 3 would need `creature::single` and a new recording. None does:
  `tavern-hire`'s guild has level 1, below the line. The allies' and the Mage Guild's sets
  (`castle-ally`, `guild.toml`) never open this window.
- **Tests:** `h3-map-view` `each_kinds_tactic_line` (each of the four, levels 0 to 5) and
  `a_level_shows_its_parts` (no hero, the line); `h3-map-client`
  `each_line_names_the_kind_the_engine_tells` (each of the four, a computer's seat taken over; no
  original data), `a_map_s_own_style_shows_at_its_den` (a map's tactic through the import, the Den's
  visit and the facts), `the_report_names_the_kinds`; the play game `town-thieves` expects its line.
- **Sounds:** none new (the window's presses as they were).

### 7.105 The user's last answers: the Mana Vortex, the exceptions, a hire's clock (M7, 2026-12-23)

The user's five answers of 2026-12-23, 17:10 ("All as recommended"; `docs/lanes/map-client/QUESTIONS-ANSWERED.md`),
and the inbox's last look at the town's hire.

- **The Mana Vortex** (MCL-Q301 (b); the slip: §7.2, §7.12, §7.13). In the client's profile
  (`Bugs::Fixed`) the Dungeon's Mana Vortex with the fifth guild is in its loop from the first draw on: its
  counter 10 in place of 0 at each load of a town, the opening's, a switch's and a Castle Gate's jump's
  (`View::enter_vortex_loop`, by `Opening::vortex_looped`). The original's profile keeps 0, so the recordings and
  the stills compare as before. The rule is one: *with the guild standing the counter is in the loop; from
  below it, ten on.*
  - **The guild built beside the Vortex** adds 10 in the original (0x5D6D72), the counter 0 to 9 then: the same
    function, in both profiles; since it acts below 10 alone, the client's facts after the build and the build's
    own step add it once.
  - **The Vortex built with the guild standing:** hidden from the load on, a piece keeps its counter: 10 in the
    client's profile, so its loop shows with the build; in the original's 0 (nine steps of the slip after the
    build too).
  - **A server's late answer** (`Screen::renew`) that brings the guild steps the counter the same way.
- **The exceptions registered** (`docs/08-work-process.md`, "Faithful to the original"): an ally's garrison hero
  managed from its hero screen (MCL-Q330 (a), an exploit, `MCL-QUIRK-200`; `MCL-STUB-221` lifted), a new game's
  start with no hero (MCL-Q334 (a), `MCL-QUIRK-201`) and the Upgrade's price on another's turn (MCL-Q335 (a),
  `MCL-QUIRK-202`), hidden information both; all three as built. The lane had no ledger: `docs/rules/quirks-map-client.md`
  since (in the lane's folder until `lanes.toml` named it).
- **An ally's quests** (MCL-Q331 (b)): with the quest log (`MCL-STUB-103`), which no milestone has yet;
  `MCL-STUB-220` stays, the lane's inbox tells the task that builds it.
- **A hire's clock under a window over it** (`map-client-sub1`'s note at `MCL-STUB-126`, design-m6 §6.49).
  Over the town screen the hire's cards step as the shared frames' deadline moves; a description held over its
  creature dialog, a card's held dialog and the no-room box run loops of their own that call no procedure of the
  dialog's (`popup_run_held` 0x602A40, `message_box`), so in the original the deadline stands and the overdue step
  comes as they close. Ours held the cards but let the deadline go on: the first step after came up to 100 ms
  late. Built as over the map (`Recruit::covered`, `Screen::hire_covered`). Not recorded.
- **Tests:** `town/tests.rs` `the_mana_vortex_enters_the_fifth_guild_s_loop_once`; `town/sequence/hall/tests.rs`
  `the_dungeon_s_fifth_guild_steps_its_vortex_on_by_ten` (both profiles),
  `the_vortex_loops_with_the_fifth_guild_from_each_load_in_the_client_s_profile_alone`,
  `the_vortex_enters_its_loop_with_new_facts_in_the_client_s_profile_alone`; `town/sequence/tests.rs`'s Portal's hire
  (the deadline held); play's `a_hire_without_room_shows_its_box_over_the_dialog_kept_open`.
- **Sounds:** none.

### 7.106 No choice of a player's is ever made for him (M7's review, item 3, 2026-12-24)

The user, 2026-12-23, 22:38, on the review's entry "a level-up that cannot be laid out takes the default skill":
**"Players should always get their rightful choice."** Binding for the whole client. `MCL-STUB-20` and `-21`
lifted, `-12` and `-22` narrowed.

- **Where the client answered for a player before:**

  | Case | What he lost |
  |---|---|
  | A level-up after a battle no find told: another's or a neutral map garrison's, a guarded pile, scroll or artifact fought at once from the walk (`MCL-STUB-22`), an event's guards (an event is no object of the view's) | the skill: the first offer was taken |
  | A won garrison's exchange (GAM-DEC-009) | leaving troops in it: closed unseen |
  | An event's reward's creatures with no room (GAM-DEC-004) | the creatures: lost unseen |
  | A level-up the town screen could not lay out, or whose answer was refused | the skill, at the town's close |
  | Another human's level-up in the viewer's turn after such a battle (a hot seat) | the other player's skill |
  | Over a server, a level-up open as a view opens whose hero stands on no tile of the map (a town's garrison hero), and a treasure chest's choice (the engine takes the chest off before it asks, so the new view knew no chest) | the skill; the experience: the gold was taken |
  | The army dialog where it does not open (a broken installation): a notice whose OK closed it | the creatures |

- **One mechanism** (`window::opened::over`, T10's find opened over the map, design-m8 §8.57, now at any time):
  whatever the game holds open that no box of the view asked is laid out as a find of its own (`engine::OPENED`)
  and opens once nothing holds the map: the level-up's dialog, the visit's window (the army dialog, the garrison's
  exchange) or its question. Asked for at a battle's return and after a battle's last level-up, so that it opens in
  the millisecond the map is free, and at every pass of the window's loop on an idle map, for whatever else leaves
  one open: a refused answer, the town screen's close, a server's decision come late. It answers nothing.
  - A hero that is not the selected one, stands on no tile or is another human's: its dialog in its owner's
    colours, the viewer's panels as they are (`Loop::find_opens`); a level asked again after a refused answer has a
    key of its own, or its first answer's facts would close it.
  - The levels after it: by what its answer's events tell (`opened::levels_after`), never by another find with a
    level of the same number (`laid_after`).
  - **What does not lay out ends play with an error that names it**, the game's decision as it stands: a level-up's
    dialog, a question with no box, an army dialog that does not open. `Session::answer_default` is gone: no call
    of the client can give a human's default any more (the host's own, for a computer, stays).
- **The town screen** (`town_play`): a level-up that does not lay out, or whose answer the game refuses, is left open
  with every later one of the visit (their answers would go to the first), and the map asks them after the close.
- **A view's start** (`before::close_open`): closes a town's own window alone (`MCL-STUB-93`: nothing is lost, the
  player opens the town again), never a level-up nor a visit's decision.
- **The original's garrison, read and recorded.** `visit_object`'s case 33 (0x4A9061): no question,
  `adventure_battle` 0x4AD470, then `garrison_set_owner` 0x4C6960, then `garrison_exchange_dialog` 0x5D1130. Inside
  the battle's function the winner's `hero_level_up` (0x4AE324) comes right after `manager_run`'s return, before the
  loser's leave and before the lift (`mobilize_hero`, 0x4AE8F3). Recorded (`battle-garrison`, `-exchange`, the
  situation `seq-battle-garrison`: Red's Ranger 10 points short of level 2, Blue's 15 Peasants): the hero walks
  **onto** the entrance (100) and the screen fades to the battle (350); back (710 to 810) the level-up stands over the
  map at 810, the fade in's end, nothing else changed; its OK's release at 1 660 closes it and opens the exchange
  **in the same millisecond**, move hero disabled and the Defense raised in the panel only then; the garrison's flag
  and the minimap are not drawn before the exchange's close (2 660).
- **Built from it:**
  - A map garrison's battle (33 and 219; another's or a neutral one's) is a find's fight (`Defender::Garrison`): the
    fades in place of the plain cut, the level-up, the flag, the exchange in that millisecond (`Loop::won`).
  - **The order after every battle** (a known difference of ours until now, *provisional* in §5.22 and §5.24): the
    winner's levels come before the hero is lifted again, before the ambient sounds' restart and before a beaten
    monster's removal (`monster_fight` runs after `adventure_battle`), which came first.
- **The exceptions that stay:** the server's own time limit for a level-up in a timed game (60 s, the user's); a
  computer's side and an absent player's; the headless record player, which replays.
- **A hidden battle's question** (Quick Combat: retreat? pay to save the army?) that stands open as a server's seat's
  view opens (2026-12-28; `MCL-STUB-222`, for some days, lifted; before, answered Cancel): the view opens where the game
  stands and asks it (`before::Before::Asks`, `window::unseen`): its box over the map, the host's battle going on after
  each answer, the result window at its end (the clip's slot bare, no tune: *provisional*, the original has no such
  case), then the view opens once more from there, for no
  walk of its own began the battle. A level-up is asked at that view's start.
- **The review of the merged tree** (2026-12-28; can a human's choice still be made without him, asked twice, or
  hold the game?), mended:
  - A visit's decision that stood open as a view opened in another player's turn was closed with its default
    (`before::close_open` went by the turn): it closes what no hero's visit asks alone, the rest is asked in his turn.
  - Two heroes of a town at one level (a build's experience): the first one's level-up run out on the server, its
    dialog went on and its answer went to the second. A level-up is told by its hero and its level
    (`Session::level_open`, `opened::leveler`, `levels_after`).
  - The last level-up after a guards' battle run out on the server: the battle's rest (the reward's boxes and its army
    dialog's place in them) was not laid out; now as after an answer (`window::rested`).
  - M6's question of a starting combination (design-m6 §6.70) is no second mechanism: the client's own, asked with the
    first turn's boxes; it now stands over the window the player before left, as they do (§7.107).
  - A network game saved while a level-up stood open, loaded (design-m8 §8.63): asked at the view's start by the same
    way, tested.
- **Left:** loading a network save where a colour changes hands while a level-up of a human who is there holds the game
  answers it with its default: M8's decision (design-m8 §8.63, as the engine lets nobody else act then). A guarded pile's
  or an event's rest shows as before (`MCL-STUB-14`, `-22`). A window but the army dialog that does not open still has
  its notice, whose OK leaves it: the visit can be made again.
- **Tests:** play's `play/tests/opened.rs` (the viewer's levels, two in a row, in a hot seat and over a server;
  another human's; a hero off the map; an event's army dialog and a garrison's exchange, with the error where no box
  can be laid out; the town screen's refused level-up; the chest at a view's start), `hosted.rs`, `rejoin.rs`; the
  timeline's `battles.rs` and `opened.rs`; `paint.rs`'s and the engine's chest.
- **Sounds:** the level-up's own (`nwherolv.82m`, M5's) and the hosted windows' (M6's); no new button, no new row.

### 7.107 The last computer's window under a turn's first boxes in play (M7's review, item 5, 2026-12-23)

§7.49 left one known difference: a turn that starts with a timed event's or a town event's boxes opens them
over the screen the computers' turns left, whose bottom right panel shows the last computer's crest and the
hourglass in the original (recorded, `turn-town-visit`, §7.48), and in play still the viewer's own hero's,
town's or date's window from before End Turn. Read again for it (`status_window_choose` 0x415DE0,
`status_window_other_turn` 0x415F20, `status_other_turn_create` 0x453250, `status_other_turn_step` 0x4536F0
whole; `next_player_turn`'s two starts 0x4C74F3 and 0x4C7710, `ai_player_turn`'s and `ai_hero_turn`'s first
calls):

- **One panel for all the computers' turns.** The first computer's turn builds it (its crest, the sand and the
  glass at 0); while it shows, the next one's builds none (0x415F3E). The step gives it the next crest: called at
  each hero's turn and from its planning, once 50 ms have passed since the last, it finds another current player,
  sets the crest and empties the glass; the sand goes on where it was. So a player sees each crest in turn while
  the computers think, and at last the last one's.
- **A human's start touches it not before its boxes** (0x4C7710 to 0x4CC83F: the minimap and four buttons), so
  it stands under them until the start's redraw asks for the date's window (0x4CC8A7).
- **A hot seat's cover is no such place:** it asks for the date's window itself (§5.31; recorded, the `seat-*`
  sequences), so the boxes over it show the new day's date, as built.
- **A server's game:** the message of another player's turn begun (1016) builds the panel anew each time
  (0x405F53), a human's too; `turn_start_screen` draws no panel before the boxes. The last turn begun is shown
  there as well.

**Built:**

- `engine::Played::before`: the window of the player whose turn began last before each of the viewer's (the
  record's `TurnStarted`, told to every player, seen or not: the turns' order, a beaten player's place passed over),
  as `turn::window` builds it: the crest, the sand and the glass at 0, the value a computer's 1 000 alone.
  **No hero's points are told or guessed** (MCL-Q43: the glass's level comes from the server one day, no number;
  this window then takes it).
- `timeline::Before::last`, set by `Painter::played_starts`; `Loop::before_open` shows it as `turn::left` has it:
  the last player's own window already drawn (its turn in sight, `Loop::ai_end`) stays as its last step left it;
  another computer's gives the new crest its sand; the viewer's own gives way. A recording's `Before::status` (the
  facts read under the first box) is as before, and `read_under` with it: play's first box adds its resources.
- No facing: the walk's group shows on no hero (none is selected under the boxes), and another player's hero's
  facing out of sight is nothing to tell.

**A computer without a hero** (MCL-Q339): it takes no step, so the original keeps the crest of the computer before
it. Ours shows the last computer's whether it has a hero or not; the original's would tell the player that it has none.
The user, 2026-12-29: so (a), `MCL-QUIRK-203`.

**Built since** (E24 L6, `MCL-STUB-224` lifted; design-last §9.62): each crest in turn while the computers think. Until then: In a single game and a hot seat their turns
take no time yet (`MCL-STUB-5`), so there is nothing to show it in; it comes with E31's computers' turns, together with
the panel kept from one computer's turn in sight to the next (ours begins it anew: the sand from its first frame). Small.

**Found with it, fixed:** a hot seat down to one human covers each of his turns too (MCL-Q73), but lost the boxes its
start fired, and his resource bar opened the day without what they give (taken off for the boxes to add):
`paint::cover_turns` puts them over the cover now, as `Painter::play_seat` does. Tested, not played.

**Found with it, built since** (E24 L11, `MCL-STUB-223` lifted): in another human's turn the original writes a line
over the crest and the player's name under it (`medfont.fnt`, colour 1, centred, 176 x 31: GENRLTXT 631 at
(0, 20), the name at (0, 123): 0x453537 to 0x4535F9; §5.2 left it out for want of such a turn).

**Sounds:** none.
