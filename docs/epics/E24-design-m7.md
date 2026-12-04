# E24 design notes, M7

Working detail of E24 M7 (the town screen; the sub-lane `map-client-sub2`): its code readings, formats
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
    10 before the loop settles on 10 to 19: **MCL-Q301** (VCMI 1.7.5 starts it at 10).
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
  T1a2's): the map entry lists each item's id, place, size and resource (`docs/exe/map.toml`).
