# E24 — archive: M1 (stills of the map view), M2 (the map moving), M3 (the adventure screen), M4 (the engine's games shown), M5 (hot seat on the adventure map), M6 (the hero's screens), M7 (the town screen), M8 (live play against the server) and their review lists

Moved out of `E24-map-client.md` on 2026-10-24, verbatim: milestone M1's task list and the review lists. M2's section and its review list moved on 2026-10-28 (M2 T6b2c), verbatim; M3's on 2026-10-31 (M3 T7c2), verbatim; M4's on 2026-11-23 (M4 T6), verbatim with T6's additions to its review list, at the end. M5's on 2026-12-05 (M5 T8, its closure), verbatim but its task line's end, with the closure's additions to its review list. M7's on 2026-12-23 (its closure), verbatim but its task line's end, with the closure's additions to its review list. M6's on 2026-12-28 and M8's on 2026-12-30 (their closures), verbatim, with the closures' additions to their review lists.

### M1 — stills of the map view

- **Code readings** (research item 9 among them): the view's tiles (terrain, rivers, roads, the
  map's edge, the unexplored tiles and their edges), the moment (which frame an animated object
  or tile and which colour cycle a still shows at a game time), the objects' draw order and
  their shadows, heroes, their flags, boats, the owners' colours.
- **The crate and its data:** `clients/crates/h3-map-view` (a pure library, the scene and its
  draw list, as `h3-view`'s; the adapters in its binary) and `clients/map/` (the map's asset
  tables, the adventure screen's layout at 800 × 600, the capture set); the gate checks the
  tables' names against the archives.
- **`h3-map-view render <h3m> --view x,y,z [--at <ms>]`:** a PNG of the adventure screen's
  frame and the map view at that view and moment: terrain, rivers, roads, the edge, objects and
  shadows in the original's order, heroes and flags, owned objects in their owner's colours, the
  unexplored tiles.
- **The comparisons:** the harness loads the same map in the original (`h3adv.py`), sets the view
  and the moment, dumps the screen; the frame outside the panels is compared exactly. The
  situations: the writer's maps built for one drawing question each (terrain transitions,
  overlapping objects, heroes by class and facing), and shipped maps at chosen views (their
  random objects read from memory).
- **Done:** T1a (2026-10-23): the view's passes, tiles, edge, unexplored tiles and the moment
  read, VCMI compared (`E24-design.md` §1; MCL-Q1, answered: the width). T1b (2026-10-23): the
  objects' draw lists, layers and passes, shadows, heroes and boats read, VCMI's ten
  differences and T4's situations (`E24-design.md` §2). T2 (2026-10-23): the crate
  `h3-map-view` (the static art from `RawMap`, the live part, the tables
  `clients/map/assets/base.toml`, the layout `clients/map/layouts/adventure.toml`, the gate);
  the frame's picture read, T1a's open points closed by the gate (`E24-design.md` §1.9). T3a
  (2026-10-23): the writer's additions (`h3_map::writer::write_with`: tiles as given, objects of
  any template with the editor's body; `docs/formats/h3m.md`), a `cross-lane` pull request.
  T3b1 (2026-10-23): `h3-map-view render`, the frame and the view's tiles (terrain, rivers,
  roads, the edge, the unexplored tiles, the gems) as a PNG through the scene, its batch and
  compose, and the map's two drawers (`E24-design.md` §1.10; MCL-Q2 asked: the last row's road).
  T3b2 (2026-10-23): the map's stills in the original (`clients/capture/h3map.py`, the
  situations `clients/map/situations/` built by `h3-map-view situation`): eleven situations of
  terrain, water and lava, the four rivers, the roads, the edges and the unexplored tiles, all
  exact outside the panels; the clock drives the map, its palette step read from memory. T4a
  (2026-10-23; T4 split with the user into T4a, T4b and T5's share; MCL-Q2 answered): the
  objects drawn (`h3_map_view::objects`: the `.msk` shapes, the draw lists; passes 4, 5, 7),
  the situations' objects (copied with a shipped map's rectangle, or given by DEF), the phases
  and frame step read from memory; six situations of copied dense corners and edge cuts, exact
  (`E24-design.md` §2.6). T4b (2026-10-23; MCL-Q3 asked and answered): the gate checks every
  object picture against its `.msk` (D8: none outside) and lists what a random object's picture
  loses; the random objects read (a copy of the random template with the drawn DEF, §2.7) and
  taken from memory (`Drawn`); shipped maps loaded whole: five views of four maps, one
  underground, with random artifacts, monsters and resources, exact; research item 9 closed.
  T5a (2026-10-23; T5 split with the user into T5a and T5b): heroes and boats read (their groups
  by facing, frames, flags, the coast's waves, a hero's boat; `E24-design.md` §2.8) and drawn as
  two-row objects among the layers (passes 5 and 7), taken from memory with their facings; the
  situations' heroes of any colour and class, Red's walks by play, boats; five situations (the
  18 classes × 8 facings, heroes among objects: D4, D5; boats: D7), exact. T5b1 (2026-10-24; T5b
  split with the user into T5b1 and T5b2; MCL-Q4 asked and answered): the owners' colours read (the owned
  classes, the vertical garrison and the AB mine loaded as two of them, the entrance's owner,
  `game.pal`'s entries 63 to 71; D10 settled: no drawn picture loses its colours), the towns'
  pictures by their buildings and the random dwellings resolved at the load (`E24-design.md`
  §2.9); drawn (`Draw::Piece`'s flag), taken from the start and from memory; eight situations
  (owned objects of every colour, random dwellings, the nine factions' towns by their buildings,
  random towns, two shipped maps' views), exact. T5b2 (2026-10-24): the path's arrows read (passes
  6 and 8: `adag.def` by the manager's +0x48 per tile; `E24-design.md` §2.10) and drawn, taken
  from memory with the explored tiles; five situations (a path under the objects' upper parts,
  D9; a path cut by the view; two shipped maps' starts with their unexplored tiles; boats' flags
  of the seven other colours), exact, the set (40) again. T6a (2026-10-24; T6 split with the user
  into T6a and T6b; MCL-Q5 asked and answered): the half tick read (a tick at the load's progress
  step between the terrains' DEFs and the rivers' leaves the rivers a step behind for the whole
  game, `E24-design.md` §1.6), each kind's step read and drawn (`Moment::river_cycles`); `h3map.py
  drawn` (ours from each situation's kept live part, the digests in
  `map/situations/kept/drawn.txt`), the whole set (40) captured, exact, and recorded. T6b
  (2026-10-24, M1's closure): three fresh reviewers (the library, the binary and its data, the
  harness), 37 findings, 35 fixed (the fallen objects' entries taken out of built lists as
  0x4AABB0 does, the harness's checks before its writes and of its staging, a failing situation
  failing alone, `drawn`'s `STALE`, the refusals of what does not fit) and 2 queued (the writer's
  edge bound, a saved game's lists); the whole set (40) captured again, exact; the review list
  accepted by the user. **M1 closed.**
- **Exit** (met at T6b): the capture set's stills match the original pixel for pixel outside the masks of
  what M1 does not draw (the panels, the mouse), or list each difference as an M2 item; the
  review list accepted; research item 9 closed by the reading and its frames.

## Review lists

The M1 review list starts here (the autonomy contract's "queue for the milestone review").

- **M1 T2, the formats** (*provisional*): the map's tables keyed by the `.h3m`'s codes, not the
  packs' keys (the static art is the raw map's); `[map]` holds the moment's steps and the road's
  offset, the layout the view's place, loops, clip and the gems; the shroud's 256 pieces as data,
  their variant rules (mirror, odd x and y) in code.
- **M1 T2, the library's dependency on `h3-map`** (its raw model; no I/O): the static art is
  converted in the pure library, so its tests use the writer; the purity test is a copy of
  `h3-view`'s for this crate.
- **M1 T2, the live part at a map's start:** heroes and boats facing right (T5a: as the
  original's new game) and every tile explored (T5b2: what a start reveals is the engine's, the
  comparisons read the original's); phases 0 (the original's are random).
- **M1 T3a, the writer's additions** (the adventure lane's crate): a second entry point
  (`write_with(&Map, &Extras)`) instead of new `Map` fields and `MapObject` variants, which would
  have changed struct literals and matches in four other lanes' crates; the editor's bodies taken
  from the SoD maps' most common ones (a scroll's spell 0, the grail's radius 0 and a random
  dwelling's levels 0–6 without a default seen); heroes, prisons and hero placeholders not among
  the objects of any template.
- **M1 T3b1, the still** (*provisional*): the map's own drawers in `h3-map-view` (`draw`: the
  top-to-bottom mirror and the clip, which `h3_render::blit` lacks; a field in its `Placement`
  would change the client lane's literals) and its own asset batch (`h3-view`'s is the client
  lane's; M3's common crate may merge them); the dependency on `h3-render`; each piece clipped on
  the screen (the original's source rectangles, the same, §1.10); `render`'s flags (`--hidden`, a
  rectangle unexplored for a look at the shroud until T5 reads the original's; `--bugs`; `--at`
  on a clock that is never late); MCL-Q2's fix the default (`--bugs original` the comparisons').
- **M1 T3b2, the map's stills** (*provisional*): the situations' format (`h3_map_view::situation`:
  the writer's terrain, patches and roads, tiles given or copied from a rectangle of a shipped
  map named by its file, two heroes, the view, the hidden rectangles); the harness writes Red's
  explored bits into the game (as E17 M4 T1b writes a siege's walls) instead of revealing by
  play; a single scenario (Red human) rather than hot seat; the masks (the panels right of x 608
  and below y 552); `render --cycles` (the original's palette step) and its `--hidden` repeated.
- **M1 T4a, the objects** (*provisional*): the objects' shapes (`.msk` and the DEF's frame
  count) loaded by the binary and handed to the scene, which stays free of I/O; `render --live`
  (the harness's `live.toml`: the palette step, the frame step the screen shows, every object's
  anchor, checked, and phase); the situations' objects (`copy`'s `objects = true`, neutral,
  without the hero classes; `objects` given by DEF through the game's `Objects.txt`); the eight
  owned classes' flag runs skipped until T5b1 coloured them.
- **M1 T4b, random objects and shipped maps** (*provisional*): a situation names a shipped map
  whole (`map`), loaded with the scenario list's setup (its first human player) and its first
  day's messages closed; `live.toml`'s `viewer`, `defs` and `classes` (every object's template
  in memory); the live part's `Drawn` (the DEF the original's copy names and the object's own,
  `render` taking the own from `Objects.txt`'s last template of the class and subclass); MCL-Q3's
  fix the default (`--bugs original` the copy's); the gate's object pictures (D8 a problem, the
  random copies' losses listed, not problems).
- **M1 T5a, heroes and boats** (*provisional*): the situations' `heroes` a list (tile, owner,
  class, facing, walk; a class's hero types in order) and `boats` (tile, type, facing), the 17
  earlier situations rewritten to it (their maps byte for byte the same); the harness walks Red's
  heroes by play (a hero boards a boat so) and writes the heroes' and boats' facings into their
  records (a still's staging, as the explored bits), and `live.toml`'s `heroes` and `boats`; the
  `boats` situation's two boarding tiles given an open water picture (no hero sails on its first
  day); the boats' flags of colours other than Red's not captured (the gate checks them);
  `[map.heroes]`'s format; `Shapes` holding the frames of pictures without a `.msk`;
  `Draw::Piece`'s group.
- **M1 T5b1, the owners** (*provisional*): `[map.owners]` (the palette, the neutral entry, the
  classes with 219 and 220 as loaded) and `[map.towns]` (three lists by faction); `Draw::Piece`'s
  `flag` and `Scene::flags` (an entry of a named palette rather than a colour, the scene staying
  free of assets); the owner per object in the live part (the original's per entrance tile: the
  same but for MCL-Q4's case); `Live::at_start` taking the towns' pictures; `render --live`'s town
  check and its own picture only for an artifact (a class the game loads as another kept its DEF:
  the vertical garrison would have drawn a horizontal one); the situations' `towns` (a faction,
  an owner and `village`, `fort`, `citadel`, `castle` or `capitol`) and objects' `owner`, every
  owning colour given a hero outside the view; the random dwellings' situation drawing the Angel
  Portal's moved anchor only in about one run of two.
- **M1 T5b2, the path and the explored tiles** (*provisional*): `Live::path` as arrows by tile
  (the original's frame numbers, read from memory; choosing them from a path is M2's) and
  `Pass::PathShadow`, `Pass::Path`; `[map] path`; `live.toml`'s `explored` (a string of `0` and
  `1` per row of each level) and `path`, always written, so every comparison draws the explored
  tiles memory holds; the situations' hero `path` (one, Red's) and boat `colour` (written into the
  boarded boat's record: a still's staging, since a computer player's hero would have to board),
  a shipped map's `explored = "start"`.
- **M1 T6a, the digests and the rivers' step** (*provisional*): the kept live parts as copies of
  the stills' `live.toml` (`map/situations/kept/<id>.toml`: numbers and the DEFs' names, 1.6 MB
  for the 40, a shipped map's up to 0.3 MB), one digest per situation (its one still) in
  `kept/drawn.txt`, `drawn` in `h3map.py` beside E17's `h3drive.py drawn` rather than in it;
  `Moment::river_cycles` and `live.toml`'s `river_cycles` (the rivers' step, MCL-Q5), `render
  --cycles` setting both.
- **M1 T6b, the reviewers' findings** (*provisional*): `--bugs original`'s owner for MCL-Q4 the
  last object whose entrance is tile (0, 0), not the original's tile object (the topmost
  visitable entry, a hero standing for the one under it): compared nowhere, no shipped map has
  the case (R1-5); a kept live part records the digest of the situation it showed (its parsed
  keys), `drawn` calling one of another staging `STALE` (R3-10); the scene refuses a live part
  that does not fit the map and a picture without its shape (R1-3, R1-4), `render --live` a view,
  owner or dwelling anchor the original cannot have given (R2-3 to R2-5). Queued: the writer's
  edge bound one too generous (R2-8, the next writer pull request: the adventure lane's crate); a
  loaded saved game's draw lists (M4).

### M2 — the map moving (refined 2026-10-26, M2 T0, with the user)

The objects' animations and the terrain's colour cycles over time, the view scrolling, a hero's
walk along its path (the path's arrows), in a window at the original's frame times (`h3-sdl`)
with the map's sound, checked frame by frame against recorded sequences as E17 M2 did for the
battle.

- **Scope:** the map standing still over time (the objects' step at each redraw, every 180 ms;
  the colour cycles' ticks every 200 ms, shown at the next redraw: `E24-design.md` §1.6); the
  scroll, by whole tiles (the manager's pixel offset only a walk writes: design §3.5), by
  Ctrl and the arrow keys and the mouse at the screen's edges, at each map scroll speed, with the
  edge cursors; a hero's walk along its path: its groups and frames, its pixel steps, the timing at
  each hero speed (the enemy speed read with it), the view following it, the path's arrows
  taken away step by step, on land in the eight directions and a boat sailing; the map's sound;
  the window. **Not in M2:** boarding and landing, teleports, visits and their dialogs,
  battles, the computer's heroes moving (M4); the rest of the mouse (M3).
- **Decisions (the user, M2 T0; every recommendation taken):**
  - **Walks are scripted in M2.** The walk is built for real (its input: a hero walks along
    these tiles; M4 and M5 reuse it unchanged); in M2 its tiles come from the recorded
    sequences (the original's path, read from its memory). The engine supplies them from M4 (a
    game's record) and M5 (the player's click, the engine's path and move): the path always
    comes from the engine (server-authoritative), never from a pathfinder in the client.
  - **The map's sound is in M2** (T5): the terrain music, the objects' ambient loops, the hero's
    step sounds; the map's own (`h3_view::sound` is the battle's opening and end), on E17's
    pieces (`h3_assets::snd`, `wav`, `nanomp3`, `h3-sdl`'s audio).
  - **`h3-view`'s `clock` and `cursor` are copied** into `h3-map-view` (*provisional*, an origin
    comment each); M3 T0 proposes one common crate for both lanes (`clock`, `cursor`, `ui`,
    `text`, `layout`, `mouse`) in one `shared/` pull request agreed with the client lane, and
    the copies go.
  - **Recorded and compared as E17 M2: every frame.** `clients/map/sequences.toml`: each
    sequence a situation (of the set or its own), its options (hero speed, scroll speed) and its
    inputs with their times (a key held and released, the pointer at a place, a tile clicked
    twice), until a time. `h3map.py frames [--only <id>]` plays it in the original on the virtual
    clock 1 ms at a time and keeps every screen whose view changed, with its time and the
    state read from memory (the view's corner, the objects' step, both palette steps, the
    moving hero's tile, offset, group and frame, the arrows left): the timeline committed
    (`clients/map/timelines/<id>.txt`, numbers only), the screens local. `h3-map-view
    sequences [<id>]` makes the viewer's timeline from the situation and the inputs (every line
    as recorded, exit 1 on a difference; the unit tests replay the timelines without the
    original files) and with `--frames <dir>` draws its frame at each kept time; compared pixel
    by pixel outside the panels (the original's until M3), each frame's count recorded
    (`timelines/<id>-frames.txt`); `drawn` covers the sequences (`STALE` when one changed).
  - **Key bindings** (the user, 2026-10-26, at T1b's start): no key hard-coded in the client;
    T4's window takes every key through a table of actions, the original's keys as its defaults,
    a user file overriding them; M3 T0 moves the table into the common crate (the battle
    viewer's keys too); a screen to rebind them comes with the options dialog.
  - **The edge scroll's zones** (MCL-Q6, the user, 2026-10-26): 16 pixels on every side, the
    original's 16, 14, 16 and 15 for the comparisons only (`--bugs original`).
- **The queued M1 items:** R2-8 (the writer's edge bound): no task needed the writer, so T6b1
  made its one-line `cross-lane` pull request (#523). A loaded saved game's draw lists: M4.
- **Tasks** (the queue has each in full): T1a1, the recording and the map standing still
  (**done** 2026-10-26: `h3map.py frames`, two idle sequences; `E24-log.md`, design §3), and
  T1a2, the scroll (T1a cut at its seam before it started, the user, 2026-10-26; **done**
  2026-10-26: Ctrl and the direction keys, the edge every 70 ms, the limits, the edge cursors,
  four sequences; design §3.4, MCL-Q6 answered); T1b, the walk
  read and recorded (**done** 2026-10-26, whole: the lifted hero at the view's centre, the view
  sliding by pixels, seven sequences; design §3.5); T2, the map over time headless (**done**
  2026-10-27, whole: `h3_map_view::timeline`, `h3-map-view sequences`, the edge cursors, the
  harness's frame check, `drawn` over the sequences; T1a's six sequences exact line by line and
  frame by frame; design §3.6); T3, the walk, cut at its seam before it started (the user,
  2026-10-27): T3a, its timing headless (**done** 2026-10-27: the walk in `h3_map_view::timeline`,
  T1b's seven sequences exact line by line but the `screen` boxes; design §3.7), T3b, the walk
  drawn (**done** 2026-10-27, whole: the lifted hero at the view's middle and its blended pass 9,
  the view's offset, the late redraw drawn again; T1b's seven recorded again, every line and all
  269 frames exact; design §3.8; MCL-Q7 open); T4, the window, cut at its seam before it started
  (the user, 2026-10-27): T4a, the window replaying and the key table (**done** 2026-10-27:
  `h3-map-view window`, `h3_map_view::keys` and `replay`, every frame read back exact; design
  §3.9); T4b cut at its seam before it started (the user, 2026-10-27): T4b1, the live input
  (**done** 2026-10-27: the keys, the keypad's and their repeats, the edge scroll, the clicks, the
  hardware or drawn cursor, `Replay::give`, every change shown checked against a headless play;
  design §3.10), T4b2, the Windows build tried on the user's machine (**done** 2026-10-27:
  every frame read back exact on Windows, the delays measured, the user's findings; design
  §3.10; MCL-Q10 asked and answered), T4b3, the view's drawing made fast (the user, at T4b2:
  "the client should run on really old hardware too"; **done** 2026-10-27: the drawers by rows,
  31 times fewer instructions a view, every frame unchanged, none passed over on the user's
  machine; design §3.12; MCL-Q11 asked); T5, the sound (**done**
  2026-10-27, whole: the terrain music, the step sounds and the ambient loops read;
  `h3_map_view::sound`, cued by the timeline and the replay, played by the window; the gate's
  check of the sounds; design §3.11; MCL-Q8, MCL-Q9 open); T6, M2's closure, cut at its seam
  before it started (the user, 2026-10-27): T6a, the reviewers and their fixes (**done**
  2026-10-27: three reviewers, 29 findings, 24 fixed; the music player's five cut out as T6a2 by
  the user; design §3.7 corrected; MCL-Q11 answered), T6a2, the music player as the original's
  music thread (**done** 2026-10-27, whole: `play_music`, `music_thread` and `music_stop_fade`
  read; `h3_map_view::music` and the window's music on it, the five findings fixed; design §3.11;
  MCL-Q12 asked), T6b, the closure, cut at its seam before it started (the user, 2026-10-27):
  T6b1, the recordings again (**done** 2026-10-27: the 13 sequences, every line and all 450
  frames exact, T6a's harness changes run; the 40 stills exact; R2-8 as #523), T6b2, the
  closure with the user, cut at its seam (the user, 2026-10-27): T6b2a, the review list and the
  questions (**done** 2026-10-27: the review list accepted; MCL-Q7, Q8 and Q12 answered, MCL-Q9
  left open; a build of `master` and a checklist on the user's machine), T6b2b, the answers
  built (**done** 2026-10-28: MCL-Q7, Q8 and Q12 the client's, the original's behind `--bugs
  original`; design §3.8, §3.11), T6b2c, the hand test and M2 archived (**done** 2026-10-28:
  the window by hand on the user's machine, every item as described; M2 archived).
- **Exit** (met at T6b2c, 2026-10-28): every recorded sequence as recorded, line by line and
  frame by frame (or each difference an `MCL-Q<n>`); a situation and a sequence play in the
  window at the original's frame times, with its sound, and render headless frame by frame.

## M2's review list

**M2's review list** (the autonomy contract's "queue for the milestone review"; T6a's 29
findings all fixed, none added; **accepted by the user** at T6b2a, 2026-10-27):

- **M2 T4a, the key table** (*provisional*): the user's file a TOML table of commands by name
  (`scroll-north` … `hero-north-west`, `pause`, `frame`, `restart`, `vsync`, `fullscreen`,
  `quit`), each with its list of chords (`"Ctrl+Up"`), replacing that command's defaults, `[]`
  unbinding it; its place `--keys`, else `keys.toml` in the working directory; a chord matches
  exactly (Ctrl and a key is not the key).
- **M2 T4a, the window's own keys:** F5 pause, F6 the next frame while paused, F7 restart, F8
  vsync, F11 fullscreen, Esc quit, not `h3-view window`'s P, →, Home, F and V: the original's
  map takes the direction keys and nearly every letter (design §3.9). M3 T0's common table
  decides both viewers'.
- **M2 T4a, the replay's cursor:** drawn in the frame at the recorded point, the system's pointer
  hidden over the window and the mouse doing nothing until T4b.
- **M2 T4b1, the live input** (*provisional*): a held key's repeats are the system's (the
  original's way); the keypad's eight keys bound with the direction keys in either NumLock
  state; F9 the cursor's kind, the hardware cursor the default; the pointer over the view the
  arrow (M3's tile cursors), a click on the button's press; a situation's hero the viewer's only
  one; the pointer off the window parked off the frame (no edge scrolls); the view composed whole
  after an input (30 to 60 ms in the sandbox; an incremental scroll left for later); a user's
  file binds only the adapter's keys (`h3_sdl::Key`: 13 letters, M3's hotkeys add the rest).
- **M2 T5, the sound** (*provisional*): the tables' `[map.sound]` and a terrain's `music` and
  `step` (the format: `clients/README.md`); the volumes as gains at the settings' highest (no
  settings yet); F2 the music and F3 the effects (effects off holds the gains at 0, the loops
  running on); the music's fades applied to its samples as queued (the device's time); a track
  decoded on a thread when first asked for; the ambient slots on four streams (the original's
  category of eight handles, at most four used); a flying hero's step sound unused until M4 (the
  engine's); the cues not compared with the original (the harness plays without sound); an
  abandoned mine by H3API's flag (the map's 220 or subclass 7, its set-up not read).
- **M2 T4b2, the Windows build:** `h3-map-view.exe` looks for `clients/map` and the installation
  copy where it was built (`CARGO_MANIFEST_DIR`), so the user's `.cmd` files name `--map` and
  `--install` (`h3-view` looks above the exe; one way for both in M3 T0's common crate).
- **M2 T4b3, the view drawn fast** (*provisional*): `h3-render`'s `Screen::pixels_mut`
  (additive, the foundation's); every asset a view of the map draws at 0 decoded when the map
  loads (a big map's load longer, no decoding during a walk); the window's report gives how long
  each frame took to make; a frame of a near-empty view still about 4 ms on the user's machine
  (the inbox: the user, "we should check back in at some point").
- **M2 T6a, the reviewers' findings** (*provisional*): a key without a binding (Ctrl alone, M3's
  hotkeys) ends no path's walk yet (the adapter's keys only; the original's any key-down does);
  the option Show Route taken on (a walk a message ended shows the rest of its path again); the
  actions of one millisecond handled one after another, as the harness gives them (a click's
  walk empties only what waited behind it during a key's step); a situation's view at most the
  map's side off the map (the original's own range the harness's check); `h3-sdl`'s
  `Window::focused()` (additive; true until SDL says the focus left: Xvfb without a window
  manager sends none) and the pointer given off the frame without the focus; a point on the
  window off the frame taken as the frame's nearest (fullscreen's bars); `frames` writes no
  scroll time and releases the direction keys and Ctrl at a run's start.
- **M2 T6a2, the music** (*provisional*): `h3_map_view::music` on a clock of the frames the
  device has played, a second queued ahead and taken back when a request is taken; a track still
  being decoded holds the music (silence; the original opens its file at once) and counts as
  playing for a request of its name; a track not of 44.1 kHz stereo refused (one stream format);
  a track's place what is heard where its fade began (Miles' position not read); the sound
  without the focus not built (the inbox).

### M3 — the adventure screen (refined 2026-10-28, M3 T0, with the user)

The panels right of and below the map view drawn and working as the original's: the minimap,
the hero and town lists, the buttons, the status window, the resource bar and the date, the
status bar's hints; the mouse over the map and the panels with its cursor; on one crate both
viewers share.

- **Scope:** the common crate `clients/crates/h3-ui` (T1a, T1b); the adventure screen's dialog
  (`adventure_full_update` 0x417420's panels, the manager's +0x44 and the dialog +0x50: its
  items' ids, places, pictures and order) drawn at a map's start, the frame's fixed cost taken
  down with it (T2); the minimap (`minimap_draw` 0x412C40: the terrains' colours, the owners',
  the unexplored tiles, the view's box, the underground; T3a as a still, T3b over time); the hero list (portraits, the
  movement and mana bars, the selection, the scroll) and the town list (T4a as stills, T4b over
  time); the status window
  (a hero's, a town's, the kingdom's), the resource bar and the date (T5); the mouse (T6): the
  status bar's hints over the panels and the map, the cursor over the map by its tile, the
  clicks below; the keys during a walk (MCL-Q10: Space's cancel of the queued steps, the input
  ring's bound of 63 messages), the panels' hotkeys through the key table; the sound without the
  focus (the inbox's). Every text through the string catalogue's keys. **Not in M3:** the
  dialogs the buttons open (the kingdom overview, the quest log, the options, the spell book on
  the map, the hero and town screens), End Turn, Sleep, Move Hero and every other action of the
  engine's (M4, M5); the engine's live part (M4).
- **Decisions (the user, M3 T0, 2026-10-28; every recommendation taken):**
  - **The common crate `h3-ui`** (T6b2a's proposal in the client lane's inbox, decided by the
    user for both lanes): a crate of the client workspace common to both client lanes, as the
    foundation is (`lanes.toml`: a `shared/` pull request first). It holds `h3-view`'s `clock`,
    `cursor` (with the decoded DEF it draws, `Sprite`), `ui` (with draw items of its own, no
    longer the battle scene's `Draw`) and `text` (the string catalogue and its packs), and
    `h3-map-view`'s `keys` (the table generic over a viewer's commands) and `music` (the music
    thread's model, for the battle's end tune too). `h3-view`'s `layout` and `mouse` stay the
    battle's (the hexes, the battle's and the book's layouts, the battle's cursor; a dialog's
    format goes with `ui`). This lane moves it as T1a in a `cross-lane` pull request (the user's
    consent: the client lane's crate changes by its imports only), nothing drawn or played
    changed, `h3-map-view`'s copies of `clock`, `cursor` and `Sprite` gone; T1b takes `h3-view
    window`'s keys through the table (the client lane's inbox, 2026-10-26), **both windows'
    own keys the map's** (F2 the music, F3 the effects, F5 pause, F6 the next frame, F7 restart,
    F8 vsync, F9 the cursor's kind, F11 fullscreen, Esc quit), the letters left to the
    original's hotkeys (F the Faerie Dragon's, the client lane's M5 T3b).
  - **The panels' live part as M1's** (the epic's two inputs): what the panels show of the game
    (the viewing player's heroes and towns in their lists' order, a hero's movement and mana,
    the resources, the date, the hero or town selected) is `h3_map_view::live`'s, from the
    original's memory for the comparisons (`h3mem.py`, additive) or from the map's start; the
    engine fills it from M4.
  - **The clicks:** what changes only the view works in M3: a hero or a town chosen in its list
    and the lists scrolled, Next Hero, the underground's button, a click on the minimap, the
    status window's own; every other button shows its press and does nothing (its dialog or the
    engine's action: M4, M5).
  - **The cursor over the map** is read and built in M3 from given inputs: what the tile holds
    (the live part) and whether and in how many days the selected hero reaches it (the path's,
    never computed by the client: M2's decision), from the original's memory in a recording,
    from the engine in M4 and M5.
  - **The frame's fixed cost** (the inbox's, the user at M2 T4b3) is taken down in T2, where
    the panels change how a frame is made.
  - **MCL-Q12's provisional part confirmed:** the track asked for again during its own fade-in
    plays on, no second fade.
  - **MCL-Q9 answered** (after its context): the shore's loop on the coast's water pictures only
    (below 20), the original's 21 behind `--bugs original`; built at T0.
- **Recorded and compared as M1 and M2:** `h3map.py`'s `panels` mask shrinks by each panel
  drawn, so the 40 situations and the 13 sequences compare it from then on (`drawn` with them);
  new situations and sequences for what those do not show (several heroes and towns, the lists'
  scroll, the status window's kinds, the clicks, the cursor's kinds).
- **Tasks** (the queue has each in full): T0, M3 refined (**done** 2026-10-28; MCL-Q9's fix
  built); T1a, `h3-ui` and the move (**done** 2026-10-28: #541's `lanes.toml`, the move's
  `cross-lane` pull request; the log); T1b, the battle window's keys through the table (**done**
  2026-10-28: every key of both windows through `h3_ui::keys`, by context; the log); T2 cut with
  the user (2026-10-28): T2a, the adventure screen's dialog at a map's start, right (**done**
  2026-10-28: the dialog and the resource bar drawn, the buttons' states, the parked cursor, the
  mask in `clients/map/masks.toml`, the 40 situations and 13 sequences compared; the log); T2b
  cut with the user (2026-10-28): T2b1, the frame's fixed cost (**done** 2026-10-28: the
  widening by a table, the background drawn once, the levels' spatial index; the log), T2b2, a
  frame redrawing only what changed (kept whole by the user; **done** 2026-10-28: the drawers'
  spans, the view's cells, the changed rectangles widened and uploaded; the log); T3 cut with the
  user (2026-10-29): T3a, the minimap as a still (**done** 2026-10-29: `minimap_draw` 0x412C40
  read and built, the 40 situations exact with it; the log), T3b, the minimap over time (**done**
  2026-10-29: a scroll, a centring lift and each step's end draw it again; the 13 sequences
  recorded with it, every frame exact; the log); T4 cut with the user (2026-10-29): T4a, the
  hero and town lists as stills (**done** 2026-10-29: the slots, the bars, the towns' pictures and
  the selections read and built, three new situations and the 40 exact with them; the log), T4b,
  the lists over time (**done** 2026-10-29: a step's end draws the hero's slot, a lift that
  centres the view and a walk's end that leaves the hero unable to move both lists; the 13
  sequences recorded with them, every frame exact; the log); T4c, a changed panel item drawn
  again alone (**done** 2026-10-29: the background drawn again where its changed items reach, by
  `h3_ui::paint::reach`, and the view's cells there; `walk-1` 31.0 → 24.7 % uploaded; the log);
  T5 cut with the user (2026-10-29): T5a, the resource bar's amounts, the date and a text's reach
  (**done** 2026-10-29: `resource_bar_redraw` 0x558F20 read and built through the catalogue's keys,
  the live part's resources and date, a text's reach; the 44 situations and the 13 sequences exact
  with the bar; MCL-Q15; the log), T5b cut with the user (2026-10-29): T5b1, the status window of
  a hero and a town (**done** 2026-10-29: 0x451AB0 and 0x4521F0 read and built, the selection's
  window, the names by the catalogue or the map's own; three new situations and the 47 and the 13
  sequences exact with the window; MCL-Q16; the log), T5b2, the date's and the kingdom's windows
  and when each shows (kept whole by the user; **done** 2026-10-29: 0x450DD0, 0x452B80 and the
  date's step 0x4511A0 read and built, the chooser at every view's draw, a timed kind's end, the
  rebuilds; three new situations and two new sequences exact; the log); T6 cut with the user
  (2026-10-30): T6a, the mouse-over, cut again with the user (2026-10-30) into T6a1, the cursor by
  tile and the hints of the panels and the map but the map's 58 own cases (**done** 2026-10-30:
  0x40E360, 0x40DEB0, 0x40B150's frame, 0x403010 read and built; three new sequences exact, their
  status bar compared; MCL-Q17 to MCL-Q19; the log), and T6a2, those cases, cut with the user
  (2026-10-30) by what runs the hint into T6a2a, the 35 classes of the visit marks (**done**
  2026-10-30: their cases read and built, the facts' `visits`, MCL-Q18's fix; four new sequences
  exact with the status bar; the log), and T6a2b, the 20 of the owners and contents (kept whole by
  the user; **done** 2026-10-30: the seven sub-functions and the nine quests' texts read and
  built, the facts' contents, the writer's quests; four new sequences exact with the status bar;
  MCL-Q20, MCL-Q21; the log); every capture again with the hint unmasked moved to T7; T6b, the clicks, the
  keys during a walk, the sound without the focus, cut with the user (2026-10-30) into T6b1, the
  buttons' press and hotkeys, the lists' clicks and Next Hero (**done** 2026-10-30: 0x4097E0,
  0x409A70, the button's loop, `hero_select` and `town_select` read and built; two new sequences
  exact with the status bar; MCL-Q22; the log), T6b2, the underground, the minimap's click and
  the status window's (**done** 2026-10-30: the command 4, `minimap_click` 0x40A0C0 whole with
  its loop, the items' press and release and the status window's click 0x409FD8 read and built;
  the situation's underground; three new sequences exact with the status bar; MCL-Q23, MCL-Q24;
  the log), and T6b3, the keys during a walk and the sound without the focus (kept whole by the
  user; **done** 2026-10-30: Space, the input ring and the walk's end, the focus's loss and return
  read whole and built; four new sequences exact with the status bar; MCL-Q25, MCL-Q26; the log);
  T7, M3's closure, cut with the user (2026-10-30): T7a, the status bar's hint compared
  everywhere and everything recorded again (**done** 2026-10-30: `masks.toml`'s `hint` and
  `hinted` gone, the 50 situations and the 35 sequences exact on the whole screen, 1 368 frames; a
  path's staging and a map-named town's hover facts fixed in the harness; the log), beside it M3's
  review by six fresh reviewers on fractions (42 findings on `map-client/e24-m3-t7-review`), T7b,
  the findings consolidated and fixed, cut with the user (2026-10-31) into T7b1, the redraw's
  and the input's (**done** 2026-10-31: F2-1 to F2-8 and F4-1 to F4-9 fixed, MCL-Q25's answer
  built; `drawn` all the same; the log), and T7b2, the panels', the mouse-over's, the harness's
  and the rest's (kept whole by the user; **done** 2026-10-31: the 24 findings fixed, noted or
  declined; `drawn` all the same, two sequences exact under Wine; the log); T7c cut with the user
  (2026-10-31): T7c1, the review list, the questions and the hand test (**done** 2026-10-31: the
  list accepted; MCL-Q13 to Q15 and Q20 to Q24 answered, Q22's and Q24's fixes for T7c2; the
  Windows build's catalogue read beside `--map`; the hand test passed, all as described; the log), T7c2, MCL-Q22's and Q24's
  answers built and M3 archived (**done** 2026-10-31: the hint of the mouse's item drawn again
  after a redraw, a hotkey's button released during a hold, MCL-Q28 asked and answered with
  them, the original's behind `--bugs original`; `drawn` all the same; the log); M4's
  refinement its own task after it (M4 T0). A task that grows is cut at a seam agreed with the
  user.
- **Exit:** every situation and sequence as recorded on the whole screen (no `panels` mask
  left, or each difference an `MCL-Q<n>`); the view-only clicks, the hints and the cursor in the
  window; `h3-ui` the only copy of what both viewers share; M3's review list accepted; a hand
  test on the user's machine.

## M3's review list

**M3's review list** (the autonomy contract's "queue for the milestone review"; **accepted** by
the user at T7c1, 2026-10-31, as built; the two schemes of the `hero` family's keys, by type here
and by the asset tables' name in the battle client, stand until a translation needs one):

- **M3 T1b, the key file's tables** (*provisional*): one `keys.toml` for both windows, a TOML
  table per viewer (`[map]`, `[battle]`; anything else refused, M2's top-level commands too),
  each window reading its own; the battle's commands named `log-up`, `dragon-spell`,
  `surrender` … `defend`, `book-close` … `book-tab-down`, `box-ok`, `box-cancel`, `aim-cancel`,
  `result-ok` and the window's own as the map's.
- **M3 T1b, the contexts** (*provisional*): a command is taken everywhere (the window's own but
  quit, a frame on and restart) or in one context (the battle's: nothing open, the spell book, a
  message box, an aim, the result window; the map: one); a chord is refused on two commands one context takes, so
  Esc is quit, the book's close, the box's Cancel and the aim's give-up at once, and a user's
  pause on Space is refused in the battle (Defend's). The hotkeys left the dialogs' layouts
  (`h3_ui::ui::Button`'s `keys`): the table's defaults are their only copy.
- **M3 T1b, behaviour changed in the battle window:** the book takes every key while open (the
  panel's letters and the dragon's F reached the battle under it before); unattended, Esc quits
  whatever is open (the aim's and the box's Esc before) and the right button no longer gives an
  aim up; a chord with Ctrl held gives nothing unless bound (Ctrl and ↑ scrolled the log before).
- **M3 T2a, the mask's file** (*provisional*): `clients/map/masks.toml`'s `panels`, the rectangles
  M3's later tasks draw, read by `h3map.py` and by the viewer's `sequences` (its `screen` lines:
  the box of the change outside them, the whole screen otherwise).
- **M3 T2a, the live part's kingdom and pointer** (*provisional*): `kingdom = { heroes =
  [[asleep, movable], ...], towns, selected = [kind, place], tops, quests }`, `buttons = [move,
  next]` (the states memory holds), `pointer = [x, y]`
  (a still's cursor, the arrow); a hero's `movable` read as points left (a step leaves 0 or at
  least the cheapest step, 0x481182), the quest log's test without the quest's text;
  `Live::at_start` the viewer's heroes in the map's order, the first selected.
- **M3 T2a, the buttons in a walk** (*provisional*, as the recordings show them, design §4.1):
  move hero set at a path's click (its green arrows), kept through the path's walk to its end
  (off on the destination, else by the rest's green arrows), on at a key's step that lifts the
  hero and off at one once it is lifted; a walk whose rest has no green arrow leaves its hero
  unable to move (the step set its points to 0) and next hero follows the kingdom; a key's
  step's end does not set next hero (no recording shows one that ends the points); the live
  part's `buttons` the states memory holds (a stale one kept, `walk-sail`); the engine's from M4.
- **M3 T2b1, the frame made once** (*provisional*, design §4.2): `h3_render::screen::Widening`
  (a format's 65 536 pixels widened once), `Screen::cut` and `copy_rect`, `h3_ui::cursor::
  Cursor::rect` (additive, the common foundation's); `compose::Composer` (the background drawn
  while the frame's picture and the dialog's draws stay, the rectangle the view's draws cover
  restored from it); `scene::TileIndex` and `scene_in` (a level's spatial index, built at the
  load and again when the live part's objects change); the window's `--check` line `widened`.
- **M3 T2b2, a frame redrawing only what changed** (*provisional*, design §4.3): `draw::Spans`
  (each frame's rows as spans of literal pixels and of runs, made as its DEF is decoded;
  `Batch::drawable`), the gems through the raw drawer (so a cell cuts them); `scene::ViewPlace`
  (`Scene::view`: the view's clip, origin and tile); `compose::Composer`'s 32 × 32 cells compared
  with the last scene's, the clip's pixels moved with the view (only on a background of one
  colour across the clip), `damage`, `compose_owned`; `damage::History` and `tidy`;
  `h3_render::screen::Widening::widen_rect`, `h3_sdl::Window::present_part` and
  `present_read_part` (additive, the common foundation's); the painter's assets decoded when the
  composer finds one missing (no scene's names collected a frame); the window's `--check` line
  `afresh` (T2b1's `widened`: each frame made against the same frame composed afresh) and its
  timing line's `uploaded`.
- **M3 T3a, the minimap's tables and draws** (*provisional*, design §4.4): `[map.records]` (the
  tile records' rules, moved out of `[map.sound]`) and `[map.minimap]` (the palette entries, the
  owned and blocking classes, each size's `columns`, `rows` and box, a scale as its f32's bits:
  `0x3FAA3D71`, truncated exactly in integers); `h3_map_view::record` and `minimap` (`Base` in
  `TileIndex`, built with the level; `TileIndex::build` takes the layout and refuses a level with
  a terrain the tables lack); the scene's `Minimap` and `Radar` draws, the composer's minimap
  staying put through a view's move; the owned object without an entrance on the map coloured
  as MCL-Q4's answer gives its flags (its owner; the original's terrain colour under `--bugs
  original`); `masks.toml`'s `stills` (until T3b).
- **M3 T3b, the minimap's last draw** (*provisional*, design §4.4): the timeline's `Minimap` (the
  view's corner and the selected hero's tile at its last draw: a scroll that moves the view, a
  lift that centres it) in each `Draw`; the live part's `minimap` (`minimap::Shown`, the hero by
  its index), none in a still; the level's colours made once with the index, its explored tiles
  in them (the index built again when they change, as for the objects), shared by `Arc` with the
  heroes over them (`Tiles::colours`, `heroes`, `shown`); `masks.toml` one list again (`panels`).
- **M3 T4a, the lists' tables, items and live part** (*provisional*, design §4.5): `[map.lists]`
  (`portraits` from `hero_table` 0x679DD0's 163 records; the bars' `step`, `round`, `top`, `from`;
  the towns' frames in `itpa.def`); the layout's items 15–29, 32–36, 39–43 as the constructor's
  (the portraits' layout picture `hpsxxx.pcx`, the frames' `hpsyyy.pcx`); `h3_ui::ui::Shown::
  pictures` (additive, the common crate's: a picture item's picture by its id);
  `panels::selections` (the selected hero's frame or the selected town's mark drawn after the
  items, as 0x4038C0 does; the mark's leftover frame, a redraw artifact, not copied); the
  kingdom's `[asleep, movable, portrait, points, mana]` and `[faction, fort, built]`, a portrait
  past the tables' refused by the scene, `Live::at_start` with no points or mana; the situations'
  `points`, `mana`, `built` and `select` (the harness's writes and selection, both lists redrawn
  by it); `masks.toml`'s `stills` (until T4b).
- **M3 T4b, the lists as last shown** (*provisional*, design §4.5): the timeline's `Draw::kingdom`
  (`Arc<Kingdom>`, the kingdom as the panels last showed it): a step's end shows the selected
  hero's points in its slot when the list shows it (the mana bar left as last shown, the slot's
  rectangle's: MCL-Q14), a lift that centres the view (the list scrolled to the hero,
  `lists::top_showing`) and a walk's end that leaves the hero unable to move every slot; memory's
  points from `Start::points` (a recording's `points` lines, `Sequence::points`: M3's walks
  scripted, the engine's from M4), taken at 0 and at each step's end; the timeline's `points`
  lines; the live part's kingdom as the panels show it (the harness reads it before writing a
  sequence's `points`); `masks.toml` one list again; the kingdom's form before T4a no longer read.
- **M3 T2a, `h3_ui::paint`**: the dialog items' drawers moved into the common crate (an `Assets`
  trait each viewer's batch implements); `h3-view` keeps its copy until the client lane takes
  this one (its inbox); a button takes a player's colours and a DEF from `Shown` by its id.
- **M3 T5a, the resource bar's texts** (*provisional*, design §4.7): the catalogue's keys
  `map.resources.amount`, `map.resources.date`, `word.month`, `word.week`, `word.day` (the
  original's from the executable's `%d` and date format and GENRLTXT 63 to 65); the viewer's
  binary reads only `panels::KEYS` of `clients/text/keys.toml` (the families left out) and stops
  on a form it cannot read; `Tables::texts` (the catalogue, empty from the committed tables: a
  key shows as itself); the live part's `kingdom` with `resources` (the original's order) and
  `date` (`[month, week, day]`), a map's start none and the first day; a situation's
  `resources` and `date`, only with a hero's selection; `h3_ui::paint::text_reach` (additive:
  the box widened by the font's overhangs).
- **M3 T5b1, the status window** (*provisional*, design §4.8): the layout's panels `status_hero`
  and `status_town` (our ids: the original's for the fixed items, the army's and the silo's by
  place) and the tables' `[map.status]` (the large portraits, the frames' offsets, the skills'
  bounds, the thousands, the halls and forts tested); the live part's `status` (a hero's type,
  `own_name`, skills, morale, luck, army; a town's name as a record of `TownName.txt`, buildings
  standing, garrison hero, army shown, silo, income; another kind not drawn), the harness reading
  the bonuses, the silo and the income from the window's own items (the original's rules
  computed: the engine's from M4); the names by the catalogue: the `hero` family keyed by the
  type in the map viewer (`hero.12`, the battle client keys its asset tables' heroes,
  `hero.base:orrin`: one key per hero for a translation needs one scheme) and a new family
  `town-name` (`TownName.txt`), `optional` (additive in `h3_ui::text::keys`: a client that lists
  no entries for it has none of its keys, so `h3-view` is unchanged); a hero's own name the map's
  (`MapArt::hero_names`: a hero object's, else a disposed hero's, `h3_ui::text::decode_1252`), a
  town's own refused by the harness (M4); the numbers by `map.status.number` and
  `map.status.thousands`; a situation's `skills`, `morale`, `luck`, `army`, `garrison`,
  `garrison_hero` and `silo` (the garrison hero a hero of Red's standing elsewhere: only the
  window reads it).
- **M3 T5b2, the date's and the kingdom's windows** (*provisional*, design §4.9): the layout's
  `status_date` and `status_kingdom` (our ids for the original's id-less counts and labels, the
  flags by row and place), the tables' `[map.status.date]` (the pictures' frames given and checked
  by the gate, the step, the sound); the live part's `status` of the kinds 1 (`frame`) and 2
  (`halls`, `allies`, `enemies`, the harness computing them from memory: the engine's from M4)
  and `selection` (the selection's window read before a kind is asked); a sequence's `status =
  [kind, end]` (`Start::asked`; a date's window at 0 the sequence did not ask refused), a
  situation's `status` and `teams` (written by the harness: the writer has no teams); the
  timeline's chooser (every draw, forced at a centring lift and a key's step's end; a window
  the live part does not give left alone); `Cue::Effect` and an audio stream of its own for a sound
  played once (the next cuts it off).
- **M3 T6a2a, the visit marks** (*provisional*, design §4.11): the live part's `[hover]` `visits`
  (per object whether the viewer knows its bonus and its mark; left out none known), derived by
  the harness from memory by the reading's rules (`h3mem.VISIT_RULES`, `Mem.visits`: the
  engine's from M4) for the hero selected as read (a click that selects another, T6b, reads them
  again); a situation's `visits` (`h3mem.Mem.write_visit`, the rules inverted: a kind's or the
  word's bit, the hero's or the player's field; a flag of several bits written as its lowest);
  `Hint::Visits` and the keys `map.hint.more` (the executable's " %s"), `map.hint.visited`,
  `map.hint.not-visited` and the family `map-bonus` (XtraInfo.txt). Recorded with a hero
  selected only: the marks a class keeps by a hero read as needing one, not recorded without.
  MCL-Q18's fix (the mouse's tile by the view's origin; the original's under `--bugs original`)
  changes the window's clicks and hints: T7's hand test.
- **M3 T7b1, a key's repeat** (*provisional*, MCL-Q25's answer, design §4.15): only a direction
  key's repeat (`Action::Repeat`, the window's by its key table's step) is dropped while a key's
  step waits; a scroll's, a hotkey's and Space's repeats wait in the ring as the original's.
  During a path's walk a repeat ends the walk as any key down; those behind it, taken after the
  walk, step once, the rest dropped behind that step.
- **M3 T7b1, the right button** (*provisional*, the review's F4-5): the window takes it as the
  mouse's on the map before any key table's binding (`RightButton` in a user's `[map]` table
  then does nothing); its down and up are messages in the ring, its down ends a path's walk, its
  up ends a button's hold; the original's help texts while it is held are not built (M4's).
- **M3 T7b1, the window's redraw and upload** (*provisional*, F2-5, F2-7): a redraw asked for
  uploads whatever the turn presents whole; a render device's reset (`SDL_EVENT_RENDER_DEVICE_RESET`,
  which loses the textures themselves) is not mapped: a rebuild in `h3_sdl` for both viewers, not
  a redraw. The rectangles another holds are dropped before widening and uploading; overlapping
  ones are not joined (a joined box can widen more pixels than the two).
- **M3 T7b2, a crafted layout or live part** (*provisional*, the review's F1-1, F3-1, F3-3,
  F6-1): a text box, a label's colour or a dialog's shadow at the integers' end saturates
  instead of being refused at the load (`h3_render::blit::darken` cut to the screen, the same
  pixels); a family's entry the data names past the catalogue (a hero, a creature, a spell …)
  and a quest's hero -1 show the empty text (`h3_ui::text::Catalogue::known`, additive), as
  MCL-Q21 (a). The gate asks `cprsmall.def` for 149 creatures' portraits
  (`status::ARMY_CREATURES`: the installation's DEF, 0 to 148).
- **M3 T7b2, the harness's staging** (*provisional*, F5-1, F5-4, F5-5, F5-7): a run's start
  releases the hotkeys and the button before its staging; `choose_each` waits for the window's
  name item; a pointer in a scroll zone is left out of the look; the button paired as the keys
  in a sequence's inputs.
- **M3 T7a, a map-named town in the hover facts** (*provisional*, the harness): `Mem.hover`'s
  `towns` give a town whose name is not a record of `TownName.txt` (a shipped map's own) as 65535,
  so a still of such a map is compared; a hint over that town shows an empty name (T7b2's F3-3)
  until M4 reads the map's town names.
- **M3 T6a2b, the owners and contents** (*provisional*, design §4.12): the live part's `[hover]`
  contents (sparse rows by object: `mines`, `banks`, `shrines`, `trees`, `witch_huts`, `quests`,
  each holding what the hint reads already decided for its player: the viewing, the shown or the
  current one, one in the comparisons; the engine's from M4), the Tent's mark a `visits` rule;
  `Hint`'s eight new variants (`Hint` now `Clone`, not `Copy`); the catalogue's 34 keys and 13
  families (a quest's text a key per type with six context forms, SeerHut.txt's columns); a
  situation's `visits` with `hero` and `guards` (`h3mem.Mem.write_content`) and an object's
  `quest` (the writer's `Extras::quests`, the adventure lane's crate, additive). The Quest Log's
  state is the shown item's now (`Mem.item_states`), not recomputed from the quests. Not recorded:
  the players apart (hot seat, M5), a defeat-hero quest without its hero (MCL-Q21), the skills
  quest's spaced texts (SeerHut.txt's variants 2 and 3: the new game drew variant 1 for it; the
  other types' variants have one text, several drawn).
- **M3 T6b1, the buttons' press, the hotkeys, the lists' clicks** (*provisional*, design §4.13):
  the timeline's `Action::Press`, `Release`, `Key`, `KeyUp` (a sequence's `press`, `release` and
  the hotkeys' letters; the window's presses and releases apart); `Hotkey` and the key table's
  eleven commands (`kingdom-overview` … `end-turn`, the original's letters); the live part's
  `[chosen]` (each hero's place, status window and path, each town's place and status window: the
  harness chooses each before 0, a situation's `choose`; `Live::at_start` what a map gives) and
  `pressed`; a command the M3 view does not build refused in a recording, nothing live
  (`Unplayable::Command`: the dialogs and the engine's actions). Not built here: after a choice
  the mouse-over's reach and the hero's own marks stay the staged hero's (the engine's from M4:
  the sequences move the pointer over the map only before their first choice); the release's hint
  is recorded, not read; the hotkeys of the sequences held to their end (their commands' dialogs
  after it). The original's hint hidden by a list's redraw: MCL-Q22.
- **M3 T6b2, the underground, the minimap's click, the status window's** (*provisional*, design
  §4.14): the tables' minimap `click` (each map size's divisor, by its f32's bits) and
  `[map.status] asked` (3 000 ms); the live part's `realm` (the kingdom's window as the original
  would build it, a `status` of kind 2: what a click shows) and `Live::at_start`'s from the map (the
  towns' halls: the start's Town Hall and City Hall bits now read; the players a human or the
  computer may play, by the map's teams); the situation's `underground` (terrains alone; the
  harness explores it whole and waits for `adventure`); the selection's window kept while a click
  shows another. Not built: the minimap's right click (its help text, M4, M5); a hero or town of the
  underground in a recording (the harness reads the view's level's heroes). The original's lost
  press on a rebuilt status window: MCL-Q23; a hotkey's release eaten by the minimap's loop:
  MCL-Q24.
- **M3 T6b3, the keys during a walk, the sound without the focus** (*provisional*, design §4.15):
  the key table's `visit` (Space) and every map key's release an action of its own (`Up`: a
  message in the ring that does nothing); the ring's count (a click two messages, everything else
  one: a scroll's Control key and a button's move before it not counted); a visit Space would
  make (the hero on an object's entrance) refused in a recording, nothing live (the engine's); the
  window's effects held (their streams unbound, `h3_sdl::Audio::hold`) and the music faded by the
  model without the focus. Not built: the window's wait for a music fade at the focus's loss
  (MCL-Q26), the system's cursor without the focus (the window keeps its own), the videos. Nothing
  stops the steps a held key queued, Space included: MCL-Q25.

### M4 — the engine's games shown (refined 2026-10-31, M4 T0, with the user)

A whole game the engine played, shown in the window as the original shows it to one player: the
original's own reactions to a game's events read and recorded first (its memory the live part,
as in M1 to M3), then the engine's records as the input, through `h3-protocol` (ADR-0020 point
8); its battles handed to the battle client's viewer in the same window.

- **Scope:** **Part A, the original's reactions, no engine needed:** the turn's change (T1: End
  Turn's action and its question when a hero can still move; the turn's end and the next
  player's start; the new day's, week's and month's steps and messages; another player's turn,
  the status window's kind 5, `AdStatNx.pcx`, the hourglass, 0x453250, with its tile, hint and
  cursors, 0x40DEB0; a computer player's moves where the viewer sees them); a visit's results
  (T2: the adventure's message box, its text, pictures, buttons and sounds, for the finds and
  questions the engine's visits make, the level-up's choice among them; a resource found, kind
  6, 0x451220, 5 seconds; a text, kind 7, 0x451820, design §4.8; an object taken, the map, the
  minimap and the panels redrawn; a flag raised; a boat boarded and left; a spell cast on the map
  recorded, MCL-Q14; a monster beaten moved to T5 by the user at T2d's start). **Part B, the engine's games through the protocol's
  whole-game record:** a record's start (T3: the static art from the map it names, the live part
  from its first observation: each object by its identity, a random object's type, the owners,
  the heroes, the boats, the explored tiles, the kingdom, a hero's status, the hover's facts; a
  town's own name from the map); a record played over time (T4: each event as Part A built it,
  the walks along the engine's paths as M2's, the record's answers in its boxes, the viewer's
  controls). **Part C:** the battles handed over and back (T5; a monster beaten, the map after a
  battle won, with them). The closure (T6). **Not in M4:**
  the hero, town, meeting and kingdom-overview screens, the quest log and every dialog but the
  message boxes (M5); play (M5); a spectator's view; shipped maps with towns (E09: of the 160,
  the engine plays 8 whole, 128 stop at a hero generated at a main town; M4's games are on those
  8 and the writer's maps); a loaded saved game's draw lists (the objects gone before the save:
  not read, M1 T6b).
- **Decisions (the user, M4 T0, 2026-10-31; every recommendation taken):**
  - **The input through the protocol, the server lane first** (ADR-0020 point 8 kept): the
    viewer plays `h3-protocol`'s whole-game messages, and an engine replay becomes a record by
    running the protocol's session in-process, as `h3-view render` does for a battle. The
    protocol has none yet (it does not depend on `h3-game`): the server lane builds the whole
    game's wire messages, a session hosting one game in-process and its per-viewer record first,
    as the start of E16 M5, refined with the user there (its inbox lists this lane's needs);
    Part A, which needs no engine, runs meanwhile. Rejected: the engine read directly with
    ADR-0020 amended (two input paths until the protocol's), this lane writing the protocol's
    adventure part (the server lane's crate).
  - **One player's view:** a record shows the game as the original shows it to that record's
    player: its fog, its own turns as played (the walks along the engine's paths, its message
    boxes with the answers the record holds), the other players' turns as the original shows a
    computer player's (the status window's kind 5, their moves where the player sees them). A
    spectator's view later (`h3_game::Viewer`'s spectator, the server lane's).
  - **The message boxes only:** the adventure's message boxes and questions (a find, a guard's
    question, the week's and month's messages, a level-up's choice), each with the answer the
    record holds, as the original shows them to that player; the hero's, a town's, a meeting's
    and the kingdom overview's screens stay M5's.
  - **The battles in the same window:** the battle client's viewer draws a battle of the game in
    the map viewer's window, as the original switches screens, and hands back with the result
    applied on the map. The client lane turns its battle window into a library entry the map
    viewer hosts (its inbox); built late in M4 (T5).
  - **From M3's answers:** MCL-Q15 (b), since the engine's treasury reaches 2³¹ − 1
    (`h3_adventure::MAX_GAIN`), past the bar's seven digits: the client writes a wider amount so
    that it fits, its form a review item, the original's behind `--bugs original` (T3); MCL-Q21
    (b): a map whose hints would name nothing is refused at the engine's import (the adventure
    lane's inbox has the cases) and at the viewer's load (T3); MCL-Q14: a cast recorded in the
    original first (T2), the fix if the stale bar shows.
- **Recorded and compared as M1 to M3:** Part A's new situations and sequences exact on the whole
  screen (`drawn` with them); Part B: the engine's start drawn as the original's on the maps both
  play, and scripted games (the same commands, no random draw between them) played in the engine
  and in the original compared frame by frame, the original's visual moment (the objects'
  phases, the clock) taken from its recording.
- **Tasks** (the queue has each in full): T0, M4 refined (**done** 2026-10-31); T1, the turn's
  change, cut in two by the user at its start (2026-11-16): T1a, the turn's end and the next day
  (End Turn and its question, the new day, week and month and their messages: the first message
  box; **done** 2026-11-17, the log's "M4 T1a"), T1b, a computer player's moves in sight with
  the status window's kind 5, cut in two by the user at its start (2026-11-17): T1b1, the reading
  and the recordings (**done** 2026-11-17, the log's "M4 T1b1"), T1b2, the viewer playing them
  (**done** 2026-11-17, whole: the user kept it uncut; the log's "M4 T1b2");
  T2, a visit's results, cut in four by the user at its start (2026-11-17, by dialog family):
  T2a, the finds told (the box with pictures, the status window's kinds 6 and 7, the turn's two
  boxes T1a left), cut again at its start (the agreed fallback): T2a1, the reading and the
  recordings (**done** 2026-11-17, the log's "M4 T2a1"), T2a2, the viewer (**done** 2026-11-18,
  whole: the user kept it uncut; the log's "M4 T2a2"); T2b, the questions and
  choices, cut in two by the user at its start (2026-11-18, as T2a): T2b1, the reading and the
  recordings (**done** 2026-11-18, the log's "M4 T2b1"), T2b2, the viewer (**done** 2026-11-18,
  whole: the user kept it uncut; the log's "M4 T2b2"); T2c, a level-up's choice (**done**
  2026-11-18, whole: the user kept it uncut; the log's "M4 T2c"), T2d, the map changed by a
  visit, cut in three by the user at its start (2026-11-18, by family; "a monster beaten" moved to
  T5): T2d1, a flag raised (**done** 2026-11-18, the log's "M4 T2d1"), T2d2, a boat boarded and
  left (**done** 2026-11-19, whole; the log's "M4 T2d2"; MCL-Q35), T2d3, a spell cast on the map
  (**done** 2026-11-19, whole: Summon Boat, the user's choice; the log's "M4 T2d3"; MCL-Q14 seen);
  T3, a record's start, cut in two by the user at its start (2026-11-19, the map's view first):
  T3a, the record read and the map view's live part (**done** 2026-11-19, whole; the log's "M4
  T3a", design §5.9; `MCL-STUB-1`), T3b, cut in two by the user at its start
  (2026-11-19, the panels first; a fact the record lacks an `MCL-Q<n>`, never a rule copied):
  T3b1, the panels' live part (the kingdom, the status window, a town's own name, MCL-Q15 (b))
  on the whole screen (**done** 2026-11-19, whole; the log's "M4 T3b1", design §5.10; MCL-Q36);
  T3b2, the hover's facts, a town's picture by its buildings and the shipped
  maps (**done** 2026-11-19, whole: the user kept it uncut; the log's "M4 T3b2", design §5.11;
  MCL-Q37, MCL-Q38); the object identity asked of the adventure lane withdrawn by the user (the same day,
  the server lane's note of 2026-11-12: the view's objects in tile order, found by type and
  anchor; an object added in play, T4's, drawn after the file's), a random artifact's drawn
  artifact still asked (the view names none); T4, a record played, cut in three by the user at
  its start (2026-11-19, by event family): T4a the viewer's own turns, cut again at its start (the
  agreed fallback): T4a1, the reading and the recordings (**done** 2026-11-19; the log's "M4
  T4a1", design §5.12; MCL-Q39, MCL-Q40), T4a2 the viewer (**done** 2026-11-20, kept whole by
  the user: the log's "M4 T4a2", design §5.13; the three games exact but the listed gaps of
  MCL-Q39 and MCL-Q40); T4b the visits, cut in two by the user at its start (2026-11-20, by
  family): T4b1 the message boxes (the finds, the questions, the level-ups; **done** 2026-11-20,
  whole: the log's "M4 T4b1", design §5.14; MCL-Q41, MCL-Q42), T4b2 the flags and the boats
  (**done** 2026-11-20, whole: the log's "M4 T4b2", design §5.15; both games exact, no gap);
  Summon Boat moved out of T4b (the engine casts no adventure spell yet); T4c the other
  players' turns, the viewer's controls and a golden replay (**done** 2026-11-20, kept whole by
  the user: the log's "M4 T4c", design §5.16, §5.17; `game-ai` exact but MCL-Q43's gaps; ten
  golden replays viewed to their end; MCL-Q43 to MCL-Q45); T4c2 a computer's boat in sight
  (**done** 2026-11-21, whole: the log's "M4 T4c2", design §5.18; `game-ai-boat` exact but
  MCL-Q43's and MCL-Q46's gaps; MCL-Q46); the kept live parts' message texts
  as labels first (ADR-0009, found at T4a1, the user: none new meanwhile; **done** 2026-11-20,
  whole: the log's "M4, the labels"); T5, the battles handed over (the client lane's entry
  complete), cut in two by the user at its start (2026-11-21, the reading first): T5a, the
  reading and the recordings (**done** 2026-11-21: the log's "M4 T5a", design §5.19; the
  harness's battle step; `battle-won`, `battle-mine`, `battle-retreat` in `to-record.toml`;
  MCL-Q47), T5b, the viewer, cut in two by the user at its start (2026-11-21, the hosting first;
  the crate structure: `h3-map-view`'s binary depends on `h3-battle-client`, design §5.20): T5b1,
  the window hosting a record's battles, the map's sound on `HostSound` (**done** 2026-11-21: the
  log's "M4 T5b1", design §5.20; `MCL-STUB-3`), T5b2, the switch and the result as the original's
  (**done** 2026-11-21, kept whole by the user: the log's "M4 T5b2", design §5.21; T5a's three
  in `sequences.toml` as scripted games, every timeline as recorded; MCL-Q48, MCL-Q49); T6, M4's
  closure (**done** 2026-11-23, whole: the user declined a cut, the work spread over six
  reviewer and six fixer sub-agents; the log's "M4 T6"). A task that grows is cut at a seam agreed with the user.
- **Exit:** Part A's situations and sequences exact on the whole screen (or each difference an
  `MCL-Q<n>`); the engine's starts and scripted games equal to the original's frames; a golden
  adventure replay, as the protocol's record, viewable from start to end in the window with its
  message boxes and its battles; M4's review list accepted; a hand test on the user's machine
  (the map's sound by ear on a whole map, the user at M2 T4b2: the transitions sounded unclean;
  MCL-Q11's `HORSE20` to `HORSE29` listened to for its (c)).

## M4's review list

The M4 review list starts here (the autonomy contract's "queue for the milestone review").
**Accepted** by the user at M5 T0, 2026-11-24: six items asked one by one, the other 39 in a
summary, all as built (*provisional* where marked) with these answers: the record player (T4c)
as built; the original's random picks taken in turn (T4c's music, T2a2's pickup sounds, T3b1's
town name) stay so for recordings and records, play (M5) drawing them from the client's own
seeded generator; speed 4's 20 ms kept (T1b2); the library's engine dependencies (T3a) kept,
one record reader shared with the client lane at M5; the hero's pose at the attack and the
panel's buttons after a retreat (T5b2) fixed in M5 (T1); the other players' turns (T6 F1) kept,
the original's computer turn read once play shows one (after E31). The epic's M5 section
carries them.

- **M4 T1b2, speed 4's single draws on the window's clock** (*provisional*): a computer's steps
  at Computer Walk Speed 4 take no time on the map's clock (the original draws each once with no
  wait, as fast as it can); the window shows each for 20 ms of its own clock (`HOLD_MS` in the
  binary's `window.rs`), the map's clock held at their millisecond meanwhile, then the
  millisecond's own change. A recording gives no steps inside End Turn's millisecond, so only
  the engine's records (Part B) or a hand-made sequence show it (the T1b2 check used `ai-walk`'s
  walk at speed 4 in a scratch map folder).
- **M4 T1b2, a computer's turn from a recording** (*provisional*): its walk is the recorded
  timeline's `hero` lines in its turn (one hero; several, or a hero of another level, refused);
  the turn tables' standing heroes matched to the map's by owner and class (two alike refused, a
  boat's move refused); its sounds and music (`AITheme0`–`2`, the steps' sounds) not played;
  input during it dropped, the mouse's point taken; kind 5's step at every step's start, its
  50 ms deciding (which call steps it is not read); the busy cursor's hot spot the default
  cursor's (never drawn: hidden from the first seen step); the cursor's type set back to the
  adventure arrow's at the turn's end; the redraws missed caught up there before the next day's
  whole redraw (recorded, not read).

- **M4 T4c, the record player** (*provisional*; design §5.17; corrected at T6, R2-2): a record
  without a recording played by its own commands, each after 400 ms of the map waiting (a walk's
  hero chosen, its path walked 400 ms later; End Turn's key held 60 ms); a box that takes an
  answer (a question, a choice, a level-up, End Turn's question) gets the record's next answer
  when it is one, the commands before it the map does not show passed over: an offer's yes Enter
  and no Escape, a level-up its key, a choice its picture clicked at its middle with the pointer
  back in that millisecond then Enter, a School left Escape; any other box Enter; a town's, a
  hero's, an army's and a battle's commands not shown (a battle's taking no map time since T6);
  the view at the start centred on the selected hero, the original's default speeds, Move
  Reminder on.
- **M4 T4c, the playback keys** (new design): Ctrl+F2 twice as fast up to 8 times, Ctrl+F3 half
  as fast, Ctrl+F4 on to the next input (`keys::Playback`, the map viewer's own; the clock's rate
  in `h3_ui::clock`, additive); the window's own pause, a frame on and restart as for a sequence.
- **M4 T4c, a computer's turn's music** (*provisional*): `AITheme0` to `AITheme2` taken in turn by
  the turn's place (the original draws one at random); the queued step sound's wrap during a
  computer's walk as the human's (pass 9 during it not read); kind 5's step at a computer's pickup
  (recorded, its caller not read).
- **M4 T4c2, the objects' steps in a computer's turn** (*provisional*; design §5.18): the turn's
  end steps them once when due, then the deadline at least a step on from the clock (recorded,
  not read: `game-ai-boat`'s next step at 2960 after one at 2780, where `view_show_step`'s rule
  leaves the deadline at the clock); the hero before put back as the next is chosen steps them
  (`game-ai`'s 1180); the move's last step's own step read. Replaces T1b2's catch-up of every
  step missed.
- **M4 T4c2, a computer's step after its boarding in its walk** (*provisional*, not recorded: the
  Admiral's Hat's points): the hero lifted and the view drawn without a human's path.
- **M4 T4c2, MCL-Q46 (c)** (*provisional*): another player's pickup without a step in sight taken
  off the map as the next turn the record shows starts, nothing shown.

- **M4 T2a2, a find's facts without the engine** (*provisional*; design §5.3, *Built*): a
  sequence's finds take their facts from the map and the live part (the Windmill's, the Witch
  Hut's and a Shrine's from the entrance words, the Stone's, the Axis's and the Temple's visits
  from the marks, a known skill or spell from the contents, else not known); the Learning Stone's
  1 000 from the tables (no Learning known); a Spell Book and Wisdom taken as present; the days
  without a town −1 at 0; ArrayTxt 129 at one day left (not read); the selection's window built
  again at the days left's close (recorded, not read); the crest's caption's first letter
  upper-cased (PlColors' "red" shows "Red"; the loader not read). M4's Part B (T3, T4)
  takes the facts from the engine's events instead.
- **M4 T2a2, an object taken** (*provisional*): the pickup's sound `pickup01` to `pickup07` in
  turn (the viewer's own draw, not the game's roll at 0x4A4D18; no frame shows it); a step onto a
  pile or an artifact as recorded (the hero beside it, its points spent; a key's step only, a
  path's walk onto one not built); an artifact picked up taken as worn, its primary skills from
  the tables' `artifact_skills` (the packs' effects) for the hero's window; the event told once,
  its scenario test after its boxes (guards and a text alone not built); kind 6's places from
  `resour82.def`'s 82 × 93; the window uploads a dissolve's frame whole; the Magic Well from the
  reading alone (its maximum without Intelligence, its points not on the panels).
- **M4 T2b1, the harness's writes** (*provisional*; design §5.4): the words the map's load draws
  written into the game after the staging (a monster's aggression, a chest's gold, a Tree's
  price), and a hero's Diplomacy as its level alone, without a skill slot (what a monster's
  answer reads; no screen of M4 shows the hero's skills), so that each question shows without a
  seed's search.

- **M4 T2b2, a question's facts without the engine** (*provisional*; design §5.4, *Built*): as
  T2a2's finds, each question's facts come from the map and the live part at 0 (`asks::Ask::of`):
  a dwelling's guards and hire a new game's (its growth from `CRTRAITS.TXT`; guards three weeks'
  for a creature of level 5 or more, the levels the tables' `[map.asks]`, read from the
  executable's `creature_table`); a monster's offer decided in integers (the hero's power, the
  strength step, the sympathy pairs 2 n and 2 n + 1 below 112 without Conflux's, Normal's
  difficulty, the Diplomacy the situation's: the game's float factor and 32-bit sum not
  reproduced); a Border Guard's key from the Tents' marks; a chest's experience its gold less 500
  (no Learning known); the Tomb's morale lost at its first search. M4's Part B (T3, T4) takes them
  from the engine's offers and choices instead.
- **M4 T2b2, the answers' ends** (*provisional*): a question answered tells nothing at a later
  visit; a declined question from beside ends the step at its close; an answer not built is
  refused in a recording and acts as the Cancel live; the status window built again before the
  hire's question as before the guards'; GENRLTXT 424's singular for one creature (not recorded);
  Pandora's reward boxes in the event's layout, the gain shown before the Box is taken;
  `killfade.82M` a removal sound beside the pickups; a monster drawn as its attack
  (`avwattak.def`) only when visited from beside.
- **M4 T2b2, the choices** (*provisional*): a picture chosen at the press (the frame's own message
  not read); the "or" an item of its own (id 0xFEFF); choice frames in styles 7 and 10 alone; a
  visit on its entrance looks at the mouse again as a step's end does (its place in
  `hero_move_step` not read); the tables' `chest`, `arena`, `school`, `school_price`.
- **M4 T2b2, the cursor after a walk from the recording** (*provisional*): over the view after a
  walk the original's cursor is the tile's (the pathfinder's reach), which the viewer has not (the
  arrow: TRAPS, "After a walk the mouse-over has no reach"); a sequence takes that cursor's frame
  from its recorded timeline (`Start::reached`, as `Start::points` the points since M3 T4b), so
  four of the six choices (`choose-chest`, `-chest-gold`, `-arena`, `-school`) check only when it
  changes. Live the arrow. The engine's reach (Part B) replaces it; the alternative, re-recording
  them with the mouse moved off the view before the box closes.
- **M4 T2c, a level-up's facts without the engine** (*provisional*; design §5.5, *Built*): the
  levels a visit's experience reaches from the tables' thresholds and the situation's experience
  (none given: no level, a new game's draw not known; the hero selected at 0 alone), each level's
  facts (the primary skill, the offers) from the live part's `[[level_up]]` tables in order (the
  primary skill read as the third picture from the end: the harness's item order); the dialog
  shown after a find's boxes, an answer's gain or a chest's dissolve (`Reply::after`,
  `Answer::after`); the offer learned shown only where the status window shows it (Leadership's
  morale, Luck's luck: the tables' list). M4's Part B (T3, T4) takes the facts from the engine's
  `LevelUpView` instead.
- **M4 T2c, the dialog's input** (*provisional*): an offer chosen at the mouse's press (as the
  choice boxes'); the keys 1 and 2 bound in the box's context alone (`offer-left`,
  `offer-right`); a box's close (every box's) keeps the cursor where the mouse manager last drew
  it until the next poll (recorded: `level-up-right` at 2000 and 2013). Not built: the Tree of
  Knowledge's level (its OK), a battle's (T5), the offers' right-click popups, the deadline and the
  computer's choice.
- **M4 T2c, the harness's secondary skills** (*provisional*; design §5.5): a hero's eight skills
  written after the staging (every level and slot cleared first, no selection), so that a level
  offers one advance or none without a seed's search; they and the type's cleared must not change
  the morale or luck the status window shows (TRAPS).
- **M4 T2d1, a flag raised** (*provisional*; design §5.6, *Built*): the flag raised after a find's
  first boxes and before its question, a dwelling's only without guards (its creature below level
  5); of `visit_and_update`'s redraws the minimap alone (nothing else changes in the recordings);
  the reveal of radius 3 and the scenario's test left out (nothing shows); the hint and cursor over
  the object after its visit still the owners at 0; an abandoned mine without guards keeps its
  question (its record not read); the mines' incomes as the tables' `mine_income`.
- **M4 T2d2, a boat boarded and left** (*provisional*; design §5.7, *Built*): the hero turned to
  the step at the boarding's start (both recorded heroes faced it already); a key's step's own
  path drawn as one arrow (1) on its tile in the lift's whole-screen show; points 0 at either
  visit and the hero unable to move (the Admiral's Hat not built, not recorded); MCL-Q35 as the
  original's in both profiles; the key step's tail (`stuck`) after a boat's visit alone, its
  second view draw taken for the list's dialog redraw (0x4033EA not read); left out: the
  mouse-over's boats (the live part's at 0), a computer's boarding or landing, a find on the
  tile landed on.
- **M4 T2d3, a spell cast on the map** (*provisional*; design §5.8, *Built*): the spell book left
  to M5 (no screen compared while it shows; its inputs dropped but the click that closes it);
  Summon Boat alone, from the live part's `[[cast]]` table (the engine has no adventure spells
  yet); the wait for its sound not built (with sound the original's cast ends 936 ms later); the
  window's cast button does nothing; MCL-Q14's fix (the slot shown whole) under `Bugs::Fixed` on
  every slot draw, not only after a cast; the harness's `[[cast]]` table and a hero's `spells`.

- **M4 T3a, a record's start as a capture's live part** (*provisional*; design §5.9): the
  engine's start turned into `live.toml`'s table (the original's memory's terms: the copy's DEF
  names, classes, colours), applied by the binary as a capture's; T4 folds the record's events
  into `Live` itself.
- **M4 T3a, the library's engine dependencies** (*provisional*): `h3-map-view`'s pure library
  names `h3-protocol`, `h3-game`, `h3-adventure` and `h3-kernel` (all `no_std`, already in the
  workspace; its purity test's allowlist), the binary `h3-files`; its own small record reader
  beside `h3_view::game_record`'s (no dependency on the client lane's crate).
- **M4 T3a, the objects matched** (*provisional*): type, anchor and masks, else a random type at
  the anchor (a random dwelling one column left too); an object the file does not hold refuses
  the whole record; a hero faces right at the start; an object out of sight keeps the file's
  owner.
- **M4 T3a, `render --record` and `--check`** (*provisional*): the options' names and messages;
  `--packs` the repository's by default; `--check` compares only what the start says.
- **M4 T3b1, MCL-Q15 (b)'s form** (*provisional*; design §5.10): an amount of more than seven
  characters whole in `tiny.fnt` (the layout's items 1016 to 1022, centred on the line), the
  original's cut behind `--bugs original`; the executable's own `%dk` in thousands was the other
  form (it passes the box from a thousand million).
- **M4 T3b1, the panels from a record** (*provisional*): the heroes in their types' order at a
  start (every capture's), the towns in the view's order (`shipped-hoard`'s is not: T3b2), the
  first hero selected; an unnamed town named by its faction's first name (the original draws one);
  a town's window's buildings only its hall and fort (all it draws); a silo the income's resources
  but gold; morale and luck 0 and a hero able to move while it has points (MCL-Q36).
- **M4 T3b1, the harness's staging for the engine's starts** (*provisional*): `map_army`, a
  hero's and a town's `name` in the map; `bonus = "gold"` and the engine's `resources` written,
  shown by `select` then `reselect`; `h3map.py engine` and `set.toml`'s `engine` entries (the
  differences and pixels expected).
- **M4 T3b2, the hover's facts from a record** (*provisional*; design §5.11): a monster's count
  written as its word's first count, a mine's guards of several creatures as one stack of
  `hover::SEVERAL` (the live part's format, the view giving words and a creature only); a town's
  name in `[hover]` its text where the engine's view gives one, a capture's 65535 named from the
  map (`MapArt::town_names`); the visits' marks by the view's kind marks, the selected hero's
  marks (object, type, once-mark) and the player's learnt and weekly marks, per §4.11's class
  rules (only a start's, nothing visited, compared); the cursor's facts left out (MCL-Q37).
- **M4 T3b2, the comparisons** (*provisional*): a record's mouse-over compared with a capture's
  over every explored tile (the hint's text, the cursor's frame and action; five tiles named); a
  still's `pointer` over the view (inside a drawn tile off the scroll zones), its tile's cost read
  first; a shipped situation's staging keys (`bonus` with `players`, `resources`, `select`,
  `reselect`, `pointer`); the two shipped starts' level-up draws listed as differences, not
  staged.
- **M4, the kept texts' labels** (*provisional*; the runbook's "The kept texts as labels"):
  `h3lod.label`'s form (`[TABLE:record]` for a text one record formats, its conversions only
  numbers and names, the names' tables and fields of `NAME_FIELDS`; piece by piece else, numbers
  and punctuation kept, `[other: n characters]`, `[the map's text]`); the labels take no
  arguments (the viewer reads none; the record names the message); the guard a client test
  (`h3-map-view`'s `tests/texts.rs`: the grammar, no original data needed, so CI runs it).
- **M4 T4a1, the scripted games' form** (*provisional*; design §5.12): a sequence's `script`, the
  engine's commands of the same game as `h3 adventure run --script` reads them, written by hand
  from the original's walk (its recorded `hero` lines) and checked against the engine's record
  (the same tiles, the same points after each command); the scripted games' situations give
  every player a town (the original banishes one without for seven days, E10's rule) and Red a
  second hero whose selection shows the engine's resources; recorded first in
  `clients/map/to-record.toml`.
- **M4 T4a2, a sequence played from a record** (*provisional*; design §5.13): `sequences <id>
  --record <r.jsonl> --record-map <map.h3m>` (the map the engine played: the record names it by
  its bytes' hash); the record's start and turns applied after the kept live part, the
  recording's timeline only compared; the n-th walk the viewer starts takes the record's n-th
  `MoveHero` (`Unplayable::Moved` for a step off it); a turn's `[[turn]]` table from the panels
  with the date's window, `at` 0 and no heroes or boats; the client's name of a normal week
  (the week's number less one modulo 15) and month (modulo 10) for MCL-Q40 (b); the timeline's
  differences from the original's listed in `timelines/<id>-gaps.txt` (an LCS's complement, `- `
  the original's line, `+ ` ours), the frames' in `<id>-frames.txt`; a step's reveal before a
  boarding's dissolve (not read).
- **M4 T4b1, a record's visits** (*provisional*; design §5.14): a visit is a `MoveHero` with its
  events and the answers after it (another command ends it), told by the class of the object on
  its last tile with Part A's `Find` and `Ask` built from the record's facts (a Learning Stone's
  picture the record's experience; Pandora's Box's rewards the answer's gains); a later visit to
  the same tile its `again` box; a question's answers but the record's left out (the Arena's
  Cancel kept with its Attack); a level-up's OK with another offer refused; a visit from beside
  takes the record's move (its points); a chest's part not taken shown without its amount
  (MCL-Q41 (c)); `engine_seed` found by a search over the engine's seeds for draws the original
  makes at random (the level-up's); a box the loop's turn opens no longer drops the next
  millisecond's input after its first (a lingering `flush`, found by `game-asks`).
- **M4 T4b2, a record's flags and boats** (*provisional*; design §5.15): a flag raised where the
  record's `ObjectFlagged` says so, in its colour (a mine's resource its type's); a dwelling's hire
  answered `accept` told by the record's free creatures (a declined hire not built: the record
  does not name the creature); on a record a walk's boarding or landing is the record's
  (`Move::sea`) and Part A's boats and water are not asked, a boarding with no empty boat on the
  tile off the record; the viewer's turn's start built once its message is folded (the engine
  tells the new points after `TurnStarted`); a boat's dissolve keeps the status window its draw
  chose (the date's step, shown at once by the original).
- **M4 T5a, the harness's battle step** (*provisional*; design §5.19; the runbook's "A battle in a
  sequence"): a battle played on real time takes none of the sequence's time; the palette's
  pending step carried across it; from its result window until the map is the active manager
  again (the adventure manager's +0x34) no screen kept, no line, no box read; the pointer put
  back before the clock stops; a battle's situation must have one outcome however long it runs (a
  sure win without losses, a retreat). T5b compares the map's frames around the battle; the
  battle's own are E17's.
- **M4 T5b1, a record's battles in the window** (*provisional*; design §5.20): the crate's binary
  depends on `h3-battle-client` (the user's choice); a walk's battle handed over at its end, an
  answer's where its box closes, before the map's frame at that millisecond, the map's clock on
  from there as if the battle took none; a plain cut (T5b2's fades); the battle's keys and combat
  settings as `h3-view window`'s (`settings.toml` here, which its options dialog writes); its
  fidgets' seed 0; the map's sound on `HostSound`, lent with the map's effects stopped; a
  defending battle not handed over (`MCL-STUB-3`).
- **M4 T5b2, the switch and the result** (*provisional*; design §5.21): the host (the map viewer)
  draws all four fades, the battle's from the battle client's first frame and last frame (no
  change to the client lane's crate); the fade in's steps as observed (`screen_fade_in` not
  read); the palettes' next cycle 20 ms after the map comes back (as recorded: the harness's
  written-back step); a retreated hero's next selection the first hero, else the first town; T5a's
  situations changed to the scripted games' way (the new game's explored tiles, the gold bonus, a
  second hero) and the mine to an abandoned mine under engine seed 5 (the engine guards no other
  neutral mine). Known differences in the frame counts (`timelines/battle-*-frames.txt`): the
  hero's morale icon (MCL-Q36), the battle's three fade-in frames (its obstacles, MCL-Q49), the
  hero drawn standing at the attack where the original draws its moving pose (about 590 pixels at
  the hand-over and a flag column at the map's return), the panel's buttons after a retreat, the
  MINEEVNT box's resource (MCL-Q48).

### M4 T6's additions (the closure: six reviewers, their findings fixed or asked)

- **A record's start** (F4): `render --record`'s PNG the engine's start over the capture's live
  part (keys the start does not write stay the capture's; `--check` names a `defs` difference);
  `--check` passes a capture without `[chosen]` printing "not compared: the choices" and fails one
  without `[hover]`; a record whose header's `first` is not 1 (a bounded record cut at a later
  snapshot) refused; the date's month and week the client's arithmetic on the engine's
  `CalendarParams` (MCL-Q50).
- **A record's battles** (F5): a path's last node onto an object that blocks its tile (a
  monster, a pile, an artifact) visited from beside at that node, no step; the record player
  closes a switch's battle in the millisecond it shows whole; after a hero a battle took off the
  map each later hero's place one less (`Loop::slots_left`); a draw that takes both at a
  monster: the hero's dissolve, the next hero, then the monster's `killfade`; a mine's guards'
  battle lost, retreated or drawn: no box, the record's flag alone, the hero gone as a retreat's
  (MCL-Q51); the map's mouse after a battle where the battle's element last saw it, the focus
  told only if it changed, a battle reached while paused run with the device unpaused.
- **The other players' turns** (F1): a record whose viewer does not act first plays the turn
  under way at 0 as another player's, then the viewer's day; a turn under way at the record's end
  played to its last walk, the map left in its screen; each command of a computer's hero a move
  of its own (no new choice of the hero between them: `ai_hero_turn` not read); a computer's
  other results in sight from the record alone (a monster beaten off at once, a flag raised at
  the move's end, a hero lost drawn nowhere; the original's way not read); what the viewer sees
  of a walk the record's own judgement; the day's lists the record's at each table, the record
  player choosing by the map's own list; a hero the record's start does not show left out, its
  results a stepless command's (MCL-Q53).
- **A record's visits** (F2): each visit a find of its own, tied to its walk's end; its level-ups
  the record's events (any hero's, its name, class and portrait), the thresholds for recordings
  only; Pandora's Box the parts the record tells, its map text in a style-1 box before the
  question, a Box whose guards are fought telling nothing (MCL-Q54); a visit continued through its
  army dialog's commands to the close; a School of Magic bought told from the record, one left
  telling nothing (MCL-Q41); an artifact's primary skills from the tables, taken as worn
  (`SRV-STUB-7`).
- **A record's flags and boats** (F3): boats told after the start drawn at the next walk's first
  step, else at the next turn's start, a computer's built in sight at its move's end; a flag
  raised alone where the rest of a visit is not built (a hire declined or not free, a class-20
  dwelling, a Shipyard, an abandoned mine, a guarded dwelling), with the minimap; a landing whose
  facing is past 7 refused where it is played; a record's mine's box the tables' income
  (MCL-Q55); the gate requiring of each DEF only the frames the tables vouch for (MCL-Q56).
- **The harness** (F6): the battle step carries only the palette's pending step across a battle
  (the mouse poll's 33-ms grid and a timed status window's end keep the battle's real-time phase;
  no recorded battle reaches either); a sequence's options assumed never saved to the prefix's
  registry (`settings_save`'s 18 callers' conditions not read); a shipped situation's `bonus`
  needs `players`; the game's disk check's pre-flight on the run directory's file system, its band
  5 MiB to 2 GiB modulo 4 GiB, `H3_NO_DISK_CHECK=1` the escape; a scratch file's live parts kept
  with the run, not in `timelines/`; the staging's refusals (`pointer` in a sequence's situation,
  Diplomacy twice, `reselect` without `select`) in the harness only; stale engine binaries
  warned of, not refused.
- **The golden records to their end** (F7): a record's walk short of its path shows the path
  commanded and walks the record's steps (`Move::stops`), one step short a visit from beside (a
  find's, else `Loop::pass_by`: turned to the object, its points spent, nothing shown: a meeting,
  an object whose visit tells nothing), more than one short ending at the record's last step with
  the rest of the path left shown; an object a visit takes with nothing else built (a Scholar, a
  Spell Scroll) taken alone with the pickup's dissolve and sound, no box; no days without a town
  on a record (no warning, no days left, no banishment: the engine has none yet, E10,
  `MCL-STUB-4`; **kept by the user** at T6's checkpoint), the original's countdown kept for
  recordings; an unseen hero's landing boat on
  the map at the next turn's start (MCL-Q53 (c)), its later boarding leaving the empty boat
  drawn. Passed over with nothing shown: the meeting screen (M5's), an event's and a sign's box,
  the Scholar's and the Scroll's boxes.
<!-- T6 additions -->

### M5 — hot seat on the adventure map (refined 2026-11-24, M5 T0, with the user; closed 2026-12-05)

A whole game played on one machine by its human players in turn, started from the shell's
Begin: the engine's game hosted in-process by `h3-protocol`'s game session, each human seeing
its own view, every command the engine's to judge; the hand-over between humans, the turn's
clock and the battles as the original's.

- **Scope:** the player's program (the shell, then play, then the battles, in one window); the
  session in-process (a seat per human, the setup and the names by colour from `begin::Game`,
  the turn's duration on the session's clock, each human's view folded from its own frames and
  the map drawn from the current human's, each seat's record kept); live input through the
  engine (its reach and paths for the cursor, a click's path and the direction keys, lifting
  M2's input without the engine; End Turn and Move Reminder; every box M4 shows answered by the
  player as the command); the hand-over (the covered view and GENRLTXT 14, design §5.1) and the
  clock's boxes (GENRLTXT 202, 627 to 630); the battles in play (attacking, defending:
  `MCL-STUB-3`; two humans: `CLT-STUB-5`; Auto Combat: `CLT-STUB-4`); M4's carry-overs.
  **Not in M5:** the hero's screens and the visit windows (M6), the town screen (M7), live play
  against the server (M8); a computer player's turn (E31; its colours' turns end at once); the
  game's end (E10's increment 1); Load, until the engine changes a loaded game's humans (asked of
  the adventure lane by the client lane, 2026-11-21); E27 M5's system menu in play, Options and
  Save from play (the client lane's, refined once M5 hosts play).
- **Decisions (the user, M5 T0, 2026-11-24):**
  - **The milestones split:** M5 the hot seat on the adventure map, M6 the hero's screens and
    the visit windows, M7 the town screen, M8 live play against the server (the one M5 sketched
    before was all four).
  - **The engine and the server the only authority for a client** (the user's answer to
    MCL-Q54): reading a game's facts from files at run time is phased out. **Facts first:** in
    play every fact comes from the engine's view and events: no rules table of the client's, no
    map text read from the file; a fact the view lacks is an `MCL-Q<n>` and a note in the engine
    lanes' inboxes, built plainly meanwhile. **The pictures later:** the map file stays the
    source of the map's pictures (its hash checked, ADR-0020 point 8) until an ADR moves them to
    the server too, because a map the server generates should reveal its contents only as the
    player discovers them ("Later"). Recordings compared against the original keep their files
    (test tooling).
  - **The shell on top** (the user: the shell calls the map unless architecture strongly opposes
    it; least effort is no such reason). Cargo forbids package cycles and `h3-map-view`'s library
    is pure, so: the map's window, painter, sound and battle hosting move from `h3-map-view`'s
    binary into a new adapters library, **`h3-map-client`** (this lane's, as `h3-battle-client`
    was made from `h3-view`'s binary); the client lane moves the shell out of `h3-battle-client`
    into a crate of its own on top, whose binary is the player's program; the shell calls
    `h3-map-client`'s play, which hosts the battles through `h3-battle-client`, the battle again.
    Rejected: the map viewer hosting the shell; the shell calling play through a trait of its
    own with the program's `main` in the map's package (the shell's crate below the map's).
  - **A computer colour's turn ends at once** until E31's computer player gives it turns
    (`MCL-STUB-5` planned, lifted by E31's increment 2); any map plays, its computers idle.
  - **The exit measured twice:** the recorded parts (the hand-over, the clock's boxes, the
    battles' switches) as recorded under Wine; a whole two-human game on a shipped map from
    Begin to a day limit, headless by script and in the window by hand, every command the
    engine's.
  - **From M4's review list** (accepted at T0, six items asked one by one): the original's random
    picks (a computer turn's music, the pickup sounds, an unnamed town's name) stay in turn for
    recordings and records, and play draws them from the client's own seeded generator (a
    town's name the engine's where it names one); one record reader shared with the client lane
    (the place agreed with it at T2); the hero's pose at the attack and the panel's buttons after
    a retreat fixed (T1a, done); the original's display of a computer's turn read where play
    shows one (after E31: "Later").
  - **From M4's questions** (MCL-Q50 to Q56, answered one by one at T0): MCL-Q51 recorded, then
    read for the draw (T1b); MCL-Q52 read, (b) meanwhile (T1c); MCL-Q53, Q54 and Q55 asked of the
    engine lanes (their inboxes), the built forms meanwhile; MCL-Q50 and Q56 kept as built.
- **Recorded and compared as M4:** the hand-over and the clock's boxes recorded under Wine in
  hot seat (the harness's `hot_seat`) and compared frame by frame; play's frames where a scripted
  game gives both the same commands with no random draw between them.
- **Tasks** (the queue has each in full): T0, M5 refined (**done** 2026-11-24: the log's "M5
  T0"); T1, M4's hand test and carry-overs, cut in three at its start: T1a the hero on its tile
  through a battle and the panel after a retreat (**done** 2026-11-24: the log's "M5 T1a",
  design §5.22), T1b MCL-Q51 (**done** 2026-11-25: the log's "M5 T1b", design §5.23; the
  hand test's notes, still blank, wait for T2), T1c MCL-Q52 (**done** 2026-11-25: the log's "M5
  T1c", design §5.24); T2, the layering (no behaviour changed), cut in three by the user at its
  start: T2a the binary's adapters moved into `h3-map-client` (**done** 2026-11-25: the log's "M5
  T2a"), T2b play's entry for the shell and the client lane's move queued (**done** 2026-11-25:
  the log's "M5 T2b"; the API the user agreed for the client lane), T2c one record reader shared
  with the client lane (**done** 2026-11-25: the log's "M5 T2c"; `h3_protocol::record`, MCL-Q57);
  T3, the session in-process, cut in two by the user at its start: T3a the session hosted
  headless (**done** 2026-11-25: the log's "M5 T3a"; `h3_map_client::hot_seat`), T3b the session
  in the window (**done** 2026-11-26, kept whole by the user: the log's "M5 T3b", design §5.25;
  each human's view in turn, the same human's next day in place); T4, live input through the
  engine, cut in three by the user at its start: T4a the walks through the engine (**done**
  2026-11-26: the log's "M5 T4a", design §5.26; `h3_map_view::reach`), T4b every box answered as
  its command with the seeded random picks (kept whole by the user at its start; **done**
  2026-11-26 in two sessions: the log's "M5 T4b, part one" and "part two", design §5.27;
  `h3_map_view::picks`, MCL-Q59, MCL-Q60), T4c the M6/M7 notices, the facts audit and T4's acceptance game (kept whole by the user at its
  start; **done** 2026-11-27 in four parts: the log's "M5 T4c, part one" to "part four", design
  §5.28 to §5.30; `h3_map_view::notice`, `MCL-STUB-7`, MCL-Q61 to Q69); T5, the hand-over and the clock (kept whole by the user at its start; **done** 2026-11-28 in
  five parts: the log's "M5 T5, parts one and two" to "part five", design §5.31, §5.32; the
  hot-seat recordings `seat-*`, `h3_map_view::clock`, MCL-Q70 to Q77, `MCL-STUB-8`); T6, the battles in play, cut in four by the user at its start
  (2026-11-28) and a fifth at T6a's end: T6a a human's attack played live (**done** 2026-11-28 in
  three parts: the log's "M5 T6a, part one" to "part three", design §5.33; MCL-Q75 answered (b),
  MCL-Q47 read, MCL-Q78; `MCL-STUB-6` lifted, `MCL-STUB-9` to `-11`), T6b the defended and the two
  humans' battles read and recorded (kept whole by the user at its start; **done** 2026-11-28: the
  log's "M5 T6b", design §5.34; six sequences in `clients/map/to-record.toml`, MCL-Q79, MCL-Q80), T6c those built (kept whole by the user at its
  start; **done** 2026-12-01: the log's "M5 T6c", design §5.35; the six in `sequences.toml`,
  MCL-Q81 to Q83; `CLT-STUB-5`, `MCL-STUB-3` lifted, `MCL-STUB-12`, `-13`), T6d Auto Combat (kept whole by the user at its
  start; **done** 2026-12-01: the log's "M5 T6d", design §5.36; `CLT-STUB-4` lifted), T6e the guards' fights (**done** 2026-12-01 in three parts,
  cut by the user at its start; design §5.37): T6e1 the guards' questions asked and an OK
  that fights (the log's "M5 T6e1"; MCL-Q84, `MCL-STUB-7` narrowed), T6e2
  each object's boxes and flag after the battle and an event's guards as a find (the log's "M5
  T6e2"; `MCL-STUB-10`, `-9` lifted, MCL-Q85, `MCL-STUB-14`), T6e3 the record player's battles
  by the switch, the sequences `drawn`, each kind under Xvfb (the log's "M5 T6e3"; MCL-Q48 added
  to, `MCL-STUB-15`); T7, a whole game, cut in two by the user at its start (2026-12-01; day 8; the
  shell's move the client lane's, first): T7a the game headless by a script (**done** 2026-12-01:
  the log's "M5 T7a", design §5.38; `h3_map_client::script`, `clients/map/games/judgement-day.txt`,
  `MCL-STUB-16`), T7b the same game in the window by hand (kept whole by the user at its start;
  **done** 2026-12-01: the log's "M5 T7b", design §5.39; the game re-made with every dwelling's
  offer declined, the user's choice; `play --by-hand`, `h3play.py`,
  `clients/map/games/judgement-day.window.txt`; two fixes, `MCL-STUB-17`, `-18`);
  T8, M5's closure (kept whole by the user at its start, its checkpoint after the client lane's
  "Begin calls play", merged 2026-12-01 as #1298): the reviewers and their fixes **done**
  2026-12-02 (the log's "M5 T8", design §5.40: T7b's missing cover box fixed, six reviewers, 50
  findings fixed or stubbed by six fixers, `MCL-STUB-19` to `-23`, MCL-Q86; `MCL-STUB-13`,
  `-17`, `-18` narrowed); the checkpoint 2026-12-02 (the log's "M5 T8's checkpoint": the kit rebuilt and
  put on the user's machine, the shell's map folder fixed, the hand test's findings cut by the
  user into T9a to T9c, the review list read: MCL-Q87, MCL-Q88, `MCL-STUB-24`); T9, the hand
  test's fixes (cut by the user: T9a the blockers, T9b the hand-over and sounds with the review's
  two changes, T9c the facts left; the queue has each): T9a **done** 2026-12-02 (kept whole by the
  user, a monster's word folded in; the log's "M5 T9a", design §5.41: a reveal's random objects
  drawn as what they became, the fringe's too, `MCL-STUB-18` lifted); T9b **done** 2026-12-03
  (kept whole in one pull request by the user, its parts done by six workers in turn; the log's
  "M5 T9b", design §5.42: play starts a turn at the cover's OK, Move Hero under the first cover,
  the cover's sound cut at its wait's end, eight effect streams, a single game's first
  `newday.wav`, the walk's end's visit sounds, the Move Reminder by the points left, Auto Combat's
  and a computer side's refused choice Defend; MCL-Q89 to Q91, `MCL-STUB-19` lifted,
  `MCL-STUB-25`, `-26`); T9c cut in three by the user at its start (2026-12-03: T9c1 Judgement
  Day's and the primary skills', T9c2 the luck, morale and movement objects, T9c3 the Magic
  Spring, the Sirens and the Stables): T9c1 **done** 2026-12-03 (the log's "M5 T9c1", design
  §5.43: the Idol of Fortune's, the Mercenary Camp's, the Marletto Tower's, the Garden of
  Revelation's and the Library of Enlightenment's boxes, seven sequences exact; `MCL-STUB-17`
  narrowed, MCL-Q42 widened); T9c2 **done** 2026-12-03 (the log's "M5 T9c2", design §5.44: the
  luck, morale and movement objects' boxes, the Temple's seventh day, the visit's end's lists and
  buttons, the Buoy and the Mermaids from beside; eleven sequences, every frame exact but the
  Swan Pond's two, MCL-Q92; `MCL-STUB-17` narrowed); T9c3 **done** 2026-12-03 (the log's "M5
  T9c3", design §5.45: the Magic Spring's, the Sirens' and the Stables' boxes, a record's slots
  against the army held; seven sequences, every frame exact; MCL-Q93; `MCL-STUB-17` lifted); the
  second kit built 2026-12-03 (the log's "M5 T9's kit": `m5b`, on the user's machine); the second
  hand test 2026-12-03 (the log's "M5's second hand test": MCL-Q89 and Q91 kept as built, MCL-Q90
  answered: a sound slip, fixed), its findings cut by the user into T10a to T10d (the queue has
  each): T10b **done** 2026-12-03 (the log's "M5 T10b", design §5.46: a battle's hidden cursor no
  longer taken for a lost one), T10d **done** 2026-12-03 (the log's "M5 T10d", design §5.46: a
  visit's marks the mouse-over's; `MCL-STUB-23` narrowed), T10c **done** 2026-12-03 (the log's
  "M5 T10c", design §5.47: a seat's turn after its hero's cast paired again, a corpse never stood
  up by the mouse; `cross-lane` in the client lane's `h3-view`), T10a **done** 2026-12-03 (the
  log's "M5 T10a", design §5.48: a cover's fade held through a regained focus, MCL-Q90's fix, the
  single game's music fall `MCL-STUB-5`'s); the third kit built 2026-12-04 (the log's "M5 T10's
  kit": `m5c`, two parts; T10c's coverage gap closed); the third hand test 2026-12-04 (the log's
  "M5's third hand test"), its findings cut by the user into T11a to T11d (the queue's T8 entry):
  T11a **done** 2026-12-04 (the log's "M5 T11a", design §5.49: a hero's cast's turn goes on, the
  movement shade again in the client's profile; `cross-lane` in the client lane's `h3-view` and
  `h3-battle-client`), T11b **done** 2026-12-04 (the log's "M5 T11b", design §5.50: a two humans'
  battle whose defender acts first keeps the attacker in turn; the engine tells a hero coming into
  sight, `HeroSighted`, protocol v104, and a view set up again starts with it; another human's turn
  seen live, not played again before the cover; `cross-lane` in the adventure and server lanes'
  crates), T11c **done** 2026-12-04 (the log's "M5 T11c", design §5.51: the battle's tracks
  decoded ahead, a decoding settled before the hand-over, a regain keeps a pending track (MCL-Q95),
  the panel buttons' press sample, the battle's sound in the report; `cross-lane` in the client
  lane's `h3-battle-client`, the common `h3-ui`), T11d **done** 2026-12-04 (the log's "M5 T11d",
  design §5.52: the reachable tiles a monster guards in the engine's `Moves` answer, protocol
  v109, the cursor's attack there, MCL-Q37 (a) for them; a hosted dialog's close drawn at once;
  `cross-lane` in the server lane's `h3-protocol`); the fourth hand test 2026-12-04 (the log's
  "M5's fourth hand test"), its findings cut by the user into T12, **done** 2026-12-05 (the log's
  "M5 T12", design §5.53: a hero a walk reveals drawn at once, MCL-Q94 (a); the battle loaded
  once and its clips decoded ahead; the cursor after a battle reported; `cross-lane` in the
  client lane's `h3-battle-client`, the common `h3-sdl`); the fifth hand test 2026-12-05 (the log's "M5 T12's kit", "M5's fifth
  hand test": kit `m5e`; two findings reproduced here first, the user's rule since), cut by the
  user into T13, **done** 2026-12-05 (the log's "M5 T13", design §5.54: the mouse shown after a
  zone's fight's dissolve, a random monster's attack picture as what it became), MCL-Q97 to a
  recording of the original (the queue); M5's closure 2026-12-05 (the log's "M5's closure": no
  sixth kit, the user; the review list accepted with the user's conditions, M5 archived).
  A task that grows is cut at a seam agreed with the user.
- **Exit:** the hand-over, the clock's boxes and the battles' switches as recorded; a two-human
  hot-seat game on a shipped map played from the shell's Begin to a day limit, headless by
  script and in the window by hand, every command the engine's; no rules table or map text read
  in play; M5's review list accepted; a hand test on the user's machine.

## M5's review list

The M5 review list (the autonomy contract's "queue for the milestone review"). Its items up to
T8's were read at T8's checkpoint (2026-12-02, the log's "M5 T8's checkpoint": the facts audit
kept as built; play's frames not compared, accepted; the rest accepted as *provisional* but two,
changed at T9b: `MCL-STUB-19` lifted, Auto Combat's fallback for a refused choice made Defend).
The items added since (T11b's, T11c's, and the closure's additions 1 to 10 for T9 to T12 at the
end) **accepted** by the user at M5's closure, 2026-12-05 (the log's "M5's closure"), 7 to 10
after more context: 7 with the original's redraw item by item queued; 8 as built (play's numbers
are the engine's); 9 on the condition that the engine's lanes know it rests on MCL-Q39 and
MCL-Q58 (their inboxes, 2026-12-05); 10 for now, to be revisited: freezes for loading content
are not acceptable (the epic's decision "No freeze for loading content"; the lane queue).

- `h3-map-client` left out of the client workspace's coverage gate as `h3-battle-client` is
  (`clients/scripts/check.sh`; M5 T2a): its code was `h3-map-view`'s binary, under `/src/bin/`,
  out of the gate already; its own tests, `window --check`, `drawn` and the records exercise it.
- Play's entry until T3b (M5 T2b, *provisional*): the game started in-process and its first
  human's start shown standing with M2's input (the user's choice at T2b; since T3a the start of
  the human in turn, a computer's turn ended before it); the window's quit key
  ends play with `End::MainMenu`, the window closed with `End::Quit`, until E27 M5's system menu
  gives the four ends; play's report (the window's lines) on standard error.
- The record reader in `h3-protocol` (M5 T2c, MCL-Q57: the user's place, beside the writer):
  it reads the lines alone (the header's checks, the numbered messages, the refusals), each
  client keeping its own record type and readings; the line's bound 64 MB for both kinds (the
  live client's message bound; `h3-view` had 16 MB), *provisional*.
- The hot seat's session (M5 T3a, *provisional*): each seat's view folded from the frames read
  back from their text (as a client of the wire would), a gap in a seat's numbers an error; the
  turn's duration's minutes the original's table (`turn_duration_minutes` 0x641AE8) kept in
  `hot_seat::TURN_MINUTES` beside `h3-server`'s own; no level-up time and the session's default
  battle allowance under a limited duration until T5 reads the original's; a computer that may
  neither answer nor end its turn an error (`MCL-STUB-5`; since T8 its open decision answered
  with the engine's default first); the command line's begin unlimited by default
  (`--duration`; T2b's left the record 0, a minute, unused until T3a); `--turns` headless and
  `--records` (the humans' records, named on the map's stem; `h3-server record` names them on the
  replay's stem and writes every player's; written even when play fails since T8).
- The session in the window (M5 T3b, *provisional*; design §5.25): a view a window call of its
  own, set up from the seat's record since it was left (the window and the sound lent again, the
  music and loops started again at each view); the same human's next day in place (since T8 the
  session keeps each seat's frames decoded: its record since sliced, not read again); the facings each seat's window last drew (MCL-Q58 asks the
  engine's); the kingdom's heroes in the view's hero list's order (a hire at the end); the
  unattended run's seconds for the whole of play; no hand-over until T5 (one view follows the
  other).
- The walks through the engine (M5 T4a, *provisional*; design §5.26): the reach asked once per
  stand (the hero's place, the walks and turns taken), only today's (MCL-Q37); a refusal kept by
  its stand and tiles, the same walk from there refused at once; the seat's record since read
  again and its walks laid out again at each walk taken; a battle in play hosted live in the
  window since T6a (design §5.33: asked of the host at its hand-over, the record laid out again
  after it); each walk's and reach's line in play's report.
- The boxes answered through the host (M5 T4b, *provisional*; design §5.27): the answers and the
  next levels kept by the question (its find, its place among the visit's, the button) and by
  the hero and level; a stand counting the host's answers taken; the visit laid out again from
  the record at each answer; the engine's decision read through `observe`; a reply the client
  does not build what the record's answer gives the panels; a live visit's level-ups alone shown
  (the Tree's free level); each answer's line in play's report; a revisit keyed past the walks
  (`engine::REVISIT`); the client's picks (splitmix64 seeded by the game's seed, a town's name by
  its id among its faction's sixteen).
- The screens' notice (M5 T4c, *provisional*; design §5.28): the notices' words (the map
  client's own keys in `clients/text/map/`, MCL-Q68 asks whether to fold them into the common
  files); every decision the view does not ask closed by its closing answer, a fight's and a
  dwelling's guards' question declined (the user's at T4c), a Shipyard's boat and a hire question
  declined; the screens given a notice (the hero and town screens, the spell book, the kingdom
  overview, the quest log, the adventure options; sleep, the system options, view world, the
  puzzle and dig left); the town notice on any own town clicked while a town is selected (the
  original's click not read); a visit from beside told by the engine's walk, not the hover's
  blocked bit; a monster's zone's decision placed on its object; a joined monster with no room
  taken off after its army dialog.
- The facts audit (M5 T4c, *provisional*; design §5.29): **for the user to confirm**, the view
  reading the engine's own `GameRuleset` (a hero's class, an object's kind, a random object's
  shift); the reveal's two forms (`asks::Reveal`); `Gain::slotted`; a missing upgrade named as its
  level's creature in the Deity's text; the import's creature numbers copied into the view
  (`engine::Creatures`, tested against the import), or the adventure lane exposing its table.
- T4's game (M5 T4c, *provisional*; design §5.30): `Barbarian Breakout`, two humans, eight days;
  a later start's objects missing from the view on explored tiles taken off as gone; **for the
  user**: play's frames are not compared with the original's (play runs on the window's clock
  with live input and writes no digests; the headless `sequences --frames` path plays the
  scripted games through the same loop from a record and stands in; a virtual-clock driver of
  play not built); a key step onto an Obelisk refused (a blocker in the engine until E09's
  increment 8, `TWN-STUB-17`).
- The script (M5 T7a, *provisional*; design §5.38): its lines of the player's own (`to`, `auto`),
  a comment's `#`, Auto Combat's question answered Cancel, the system actor's lines refused; the
  game's replay from the session's journal (`play --replay`); `Judgement Day` to day 8 written with
  a scratch policy's help (not kept) and kept in `clients/map/games/`, its test skipped without the
  installation; the hot seat's records equal to `h3-server record`'s but the refusals and the
  commands' numbers (two sequences: the host's and each battle seat's own), with unlimited turns
  only (a timed game's `GameClock` frames are numbered in the record; `h3-server record` replays
  under `Clock::UNLIMITED`).
- The hand-over and the clock (M5 T5, *provisional*; design §5.31, §5.32; added at T8, R5-4): the
  hand-over's steps as `next_player_turn`'s (the input emptied, the cover, its box, the wait for the
  cover's sound at most 4 s, the minimap, the buttons, the clock, the timed events' boxes over the
  covered picture, MCL-Q71, then the start); a recording's humans the live part's colours with a
  hero, the first ones; the cover's sample's length frames × 1 000 over the rate rounded up; the
  timer's warnings from the loop's own clock, its start placed by the session's time left; the
  host's clock held from a turn's passing to the next view's timer start (MCL-Q76) and while a
  battle runs (MCL-Q75 (b)); in play only the expiry's box has a deadline; the chat carried by each
  line's host time (MCL-Q70); since T8 a box the start or a timed event opens drops the input the
  wait kept (else it is given with the queue's rules), each colour its own expiry box, a lone
  human's cover in place holding the clock, and a timed-out turn's view left and set up again at
  the next day's start as a hand-over's (not in place: the timeline keeps one expiry a view).
- The battles in play (M5 T6, *provisional*; design §5.33 to §5.37; added at T8, R5-4): the battle
  AI's stream (`StreamId::AGENT`) for an unowned side and, since T8, a computer colour's side; the
  battle seat's numbers echoed apart from the host's; the view set to the engine's projection at
  the battle's end and the walked hero's army the projected one (`SRV-STUB-9`), since T8 a plain
  cut's too; the zone's entry and every answer's battle by the switch, a plain cut only for a
  battle no find tells (another player's garrison: `MCL-STUB-12`); the clock held from the
  hand-over, not from the walk; Auto Combat's computer all-seeing, a refused choice replaced by
  the player's first legal battle command (which the engine's order may make a retreat); the
  guards' rest laid out again after the last hosted level-up (since T8 only while a hosted one is
  left); a bank's box, an artifact's take as a pickup's, an event's aftermath, the levels before
  Pandora's rest; since T8 the defender the battle's (`BattleStarted`), not the tile's object (a
  town's beaten visitor dissolved before the capture), and the stopgaps answering with the
  engine's default a defender's level-up (`MCL-STUB-19`), a decision a battle leaves open that the
  view asks nowhere (`MCL-STUB-20`) and a plain cut's level-ups (`MCL-STUB-21`), each a line in
  play's report.
- Play by hand (M5 T7b, *provisional*; design §5.39; added at T8, R6-6): `play --by-hand` (a
  `--check` run's battles take the mouse); `h3play.py`'s command file and its waits (a walk 0.6 s a
  step and 2 s, a battle command 15 s, `await` for a pixel's colour), since T8 its paths the
  caller's, a hung run failing and the display stopped by it; the script's Auto Combat always
  asking the hero's cast, where the window follows the Combat Auto Spells setting; the game re-made
  with every dwelling's offer declined (the user's choice at T7b); the game's final hash pinned in
  its test (since T8, TRAPS).
- M5's closure (M5 T8, *provisional*; design §5.40): a live view's input the player's alone (the
  record player's director not run for it: its Enter for a new week's message had closed a hot
  seat's cover box); `HotSeat::play` refusing a player not in turn and `HotSeat::turn` giving the
  engine's `waiting_for` first; the in-turn line naming a held level-up; a stand counting the
  battles given; the host's questions answered in the order asked, a reach first in its
  millisecond, the battles apart; the engine's "no reach" its own report line, a `Moves` tree that
  does not read ending play; the mouse-over kept current through the view (a reveal's tiles, a
  taken object's tile showing what lay under it, two taken on one tile plain land, a raised flag's
  owner, the heroes where the loop has them) and a reveal's gone objects and other players' flags
  laid over the map's (one the engine shows unowned keeps the file's owner: `Owners` has no
  "none"); every offer and choice asked or noticed (a School of War's question built from
  ADVEVENT 158, not recorded; a monster's offer placed on its anchor, its creature the file's
  subclass's for a random monster, `MCL-STUB-18`, lifted at T9a; the visit notice's words,
  `map.stub.visit`); a
  rejected End Turn a refusal line; revisits keyed by their own count; a mine's owner from the
  object; the window's clock keys (Pause, Frame, Restart, the playback keys) doing nothing in play;
  a timed event with a text alone given its box (recordings), one with neither none; the sound
  archives read once per play.
- The host's dialogs in play (E27 M5 T1b, the client lane's in this lane's crates with the user's
  consent; reviewed at T8's checkpoint, *provisional*): a timed turn's clock runs on under the
  dialog, its expiry seen once the dialog closed (the original's not read); the map's key repeats
  stay on; a closed dialog keyed by the millisecond it was asked (none asked again on a run from
  before it); the composite drawn whole at each change; the System Options button not built where
  no host lends dialogs (`h3-map-view play`).
- Two humans meeting (M5 T11b, *provisional*; design §5.50): in a battle of two humans the
  fighting human whose turn runs is the human in turn while the battle is open, whichever side
  acts (`HotSeat::turn`); a human's view starts again where another human's turn ended, that
  turn seen live on the shared screen and not played again before the cover (`HotSeat::start_of`,
  the original's hand-over; before, another human's walks in sight were played first and the
  cover lost); a view without a hero starts on its selected town; a view's start holds every hero
  the record since brought into sight (`HeroSighted`, v104) on the tile it first came into sight
  on, shown from the start rather than at its step into sight; a whole record's viewer still
  leaves such a hero out (MCL-Q53 (c)).
- The battle's start and sound in play (M5 T11c, *provisional*; design §5.51): the battle's combat
  track and end tunes decoded ahead from the walk's or answer's reply that begins it (the host
  keeping them, 34 MB a combat track); the hand-over waiting for a terrain track still decoding
  (about 180 ms in that case); in the client's profile a regained focus leaves a pending track the
  one to come (MCL-Q95, the common `h3-ui`, the battle viewer and the shell too); the panel's press
  sample at 0x40 at a press, a move back over the held button and a hotkey's key down (the boxes'
  and the stats dialog's buttons still silent); the battle's sound lines in the window's report.

### M5's closure additions (T9 to T12; the *provisional* choices not listed at their tasks)

1. The hand-over's OK (M5 T9b, MCL-Q89 (a), design §5.42): play starts the turn at the cover's
   OK, without the wait for the cover's sound the original's code shows (the user's observation
   wins for play); the recorded sequences keep the wait.
2. The sounds played once (M5 T9b, design §5.42): eight effect streams as the original's
   category 3 handles (the first free, else the next in turn); one sound's starts in one
   millisecond play as one (MCL-Q30: a start's three `newday.wav` one).
3. A walk's end's visit sound (M5 T9b, design §5.42): the tile's class from the mouse-over's facts
   (a mine's guards the view's start's, `MCL-STUB-25`); nothing played without the facts.
4. A hosted dialog's focus (M5 T9b, MCL-Q91 (b), design §5.42): the dialog's wait hands its focus
   changes to play (lost: the effects held, the music faded; regained: resumed).
5. The walk's end's test (M5 T9b, design §5.42): a key's step or a visit's end runs the
   cannot-move-on test (the lists drawn, Next Hero by the kingdom); `Loop::stuck`'s redraws stay
   the boat's.
6. Auto Combat's refused choice (M5 T9b, design §5.42): the choice, then Defend, then (none
   expected) the other legal battle commands but the Retreat and the Surrender.
7. A visit's end (M5 T9c2, design §5.44): the visiting hero's slot, the buttons and the gain's
   status window and bar drawn, the lists' other items and the status window not drawn again
   (the whole dialog's redraw empties the hint the recordings show back). The original redraws
   item by item (`hero_list_update`, `town_list_update`, `status_window_choose`) keeping the hint;
   no recorded visit differs. **Accepted;** the redraw item by item queued (the user, 2026-12-05).
8. The Magic Spring and the Sirens (M5 T9c3, design §5.45): Part A's numbers (the recordings'
   situations only) without Intelligence (as the Well's) and without Learning (as the Stone's);
   play's are the engine's (`SetSpellPoints`, `GainExperience`). A level the Sirens' experience
   reaches shows its dialog with the status window already redrawn; under a scenario's level
   limit the box tells the experience given (MCL-Q93 (b)). **Accepted.**
9. A hero a walk reveals (M5 T12a, MCL-Q94 (a), design §5.53): drawn from the walk's first step
   (a walk's tiles revealed at once, MCL-Q39) as a start draws a hero it never saw turn (its
   type's class, its owner's colour, its boat under its flag, facing right, MCL-Q58), not as the
   fog lifts. **Accepted** on the condition that the engine's lanes know it rests on MCL-Q39 (a)
   and MCL-Q58 (a): the adventure and server lanes' inboxes, 2026-12-05.
10. The battle loaded once (M5 T12b, design §5.53): the battle's clips decoded at the walk's or
    the answer's reply, beside the first frame's load, not at the hand-over; both in the window's
    loop (about 120 ms and 33 to 62 ms here; on the user's PC the walk's view's worst frame 40 ms
    late). **Accepted for now, to be revisited** (the user: freezes for loading content are not
    acceptable; the epic's decision, the lane queue).

### M6 — the hero's screens (refined 2026-12-04, M6 T0, with the user; the sub-lane `map-client-sub1`; closed 2026-12-28)

The hero's own screens and the windows a visit opens, in play's hot seat: each the original's,
drawn from the engine's view and answered with the engine's commands, where play shows a notice
today (`MCL-STUB-7`, narrowed per window).

- **Scope:** the hero screen (from the hero list's portrait or a hero clicked on the map: its
  skills, morale, luck, experience, spell points, the army with its moves, split and dismissal,
  formation and tactics, the artifacts worn and in the backpack with their moves and
  combinations, Dismiss with protocol v98's refusal); the army's parts (the creature dialog with
  Dismiss, and Upgrade where a town opens it; the split dialog; the army dialog, GAM-DEC-004, and a
  mine's Leave Guards); the recruit dialog (a dwelling's or a Refugee Camp's hire, GAM-DEC-008);
  the meeting (GAM-DEC-003) and a map garrison's exchange (GAM-DEC-009); the spell book on the map
  and the casts (GAM-SPL-001, E08 increment 15: their cursors, boxes and events); the visit windows
  (a Shipyard's boat, a market, an Altar of Sacrifice with its level-ups drawn over it, a Hill
  Fort, a University, a map Tavern; GAM-DEC-006, -010 to -013, ADV-SHY-002); the dialogs the town
  screen shows too, built for M7 to host (the parallel plan); the inbox's notes for them (this
  sub-lane's queue). **Not in M6:** the town screen (M7); the kingdom overview, the quest log and
  the adventure options (the view of the world, the puzzle map, the dig: unplaced, M6 T0); live
  play (M8).
- **Decisions (the user, M6 T0, 2026-12-04):**
  - **The scope:** the sketch plus a University, a map Tavern and a map garrison's exchange; the
    kingdom overview, the quest log and the adventure options stay unplaced.
  - **The battle's dialogs move into `h3-ui`:** the client lane's spell book (`h3_view::book`) and
    the creature's stats dialog (`h3_view::stats`) are the dialogs the map shows too (the map's
    book with its adventure spells; the map's creature dialog with Dismiss and Upgrade), so they
    move into the common `h3-ui` (M3 T0's one crate both viewers share) and both viewers use them:
    `cross-lane` pull requests (the user's consent), noted in the client lane's inbox; no second
    copy.
  - **The hero's facts from the engine, added by this sub-lane:** what the hero screen shows and
    the view lacks (MCL-Q65: the primary skills with the artifacts', morale and luck with their
    reasons; MCL-Q61: the hero's own name and portrait; MCL-Q66: a level-up offer's level) this
    sub-lane adds to the engine's view before the screen draws it: the derivation where the
    engine keeps it (`h3-heroes`, the global trap "Hero-level properties"), the fields in
    `h3-protocol`'s wire, in `cross-lane` pull requests (the user's consent), noted in the
    adventure and server lanes' inboxes; the client's tables for them (`artifact_skills`,
    `[map.level_up]`) go then.
  - **The dialogs the town shares first** (so M7 hosts them early; the parallel plan confirmed:
    they are M6's): T1 the army's parts, T2 the recruit dialog, then the rest.
- **Recorded and compared as M5:** each window recorded under Wine by the harness (situations and
  sequences that open it) and compared frame by frame; play's frames where a scripted game gives
  both the same commands.
- **Tasks** (this sub-lane's queue has each in full; each cut with the user at its start): T0, M6
  refined (**done** 2026-12-04: `E24-log-m6.md`, "M6 T0"); T1 the army's parts (cut at its start
  with the user: T1a the creature dialog and one message box in `h3-ui`, **done** 2026-12-04; T1b
  the creature dialog on the map and the split dialog, cut into T1b1 the creature dialog with its
  facts, **done** 2026-12-04 (two parts: the facts at protocol v108, then eight recordings exact,
  MCL-Q200), and T1b2 the split dialog, **done** 2026-12-05 (fifteen recordings exact); T1c the
  army dialog and Leave Guards, cut into T1c1 the dialog drawn as it opens, **done** 2026-12-05
  (twenty-five recordings exact, MCL-Q201), and T1c2 its moves and the dialog in play, **done**
  2026-12-05 (twenty-two recordings more exact, Leave Guards in play, MCL-Q202)); T2 the
  recruit dialog (cut at its start with the user: T2a the dialog read, drawn and recorded with
  its controls, **done** 2026-12-05 (eighteen recordings exact); T2b its purchase, the dialog in
  play and the War Machine Factory, **done** 2026-12-05 (twenty-one recordings more exact, the
  hire questions asked in play, MCL-Q203)); T3 the hero screen (cut at its start with the user: T3a
  the facts in the engine's view, whole, **done** 2026-12-06 (protocol v114: the looks as a public
  table, the totals, the offers' levels; MCL-Q61, Q65, Q66), T3b the screen drawn (cut at its
  start with the user: T3b1 the still, **done** 2026-12-06 (nine recordings exact; MCL-Q204, the
  engine's heroes lack the Catapult), T3b2 the mouse (cut at its start with the user: T3b2a the
  status line, **done** 2026-12-06 (thirty-one recordings exact), T3b2b the boxes (cut at its
  start with the user: T3b2b1 the hero's own, **done** 2026-12-07 (twenty recordings exact),
  T3b2b2 the things', **done** 2026-12-07 (thirty recordings exact, the hero quick view built))),
  T3b3 every
  hero's Catapult in the engine (MCL-Q204 (a), the user's; taken whole, **done** 2026-12-07:
  the core's Catapult a war machine's artifact, game state hash v48, `cross-lane`; ninety
  recordings exact without the situations' Catapult)), T3c its actions (cut at its start with
  the user: T3c1 the screen in play, its buttons and the army's moves, cut again with the user
  into T3c1a the moves and buttons read, drawn and recorded, **done** 2026-12-08 (twenty-one
  recordings exact, the engine's army and flags after them the original's), and T3c1b the screen
  in play (taken whole by the user), **done** 2026-12-08 (the screen hosted from the list and the
  map, its moves the engine's, the dismissal dissolved off the map, the army dialog's portrait;
  `judgement-day.window.txt` in step); T3c2 the artifacts' moves (cut at its start with the
  user: T3c2a the held artifact read, drawn and recorded, **done** 2026-12-08 (twenty-two
  recordings exact, one the original's backpack gap, MCL-Q205; the engine's `artifact_off`,
  `cross-lane`), T3c2b the combinations' questions and the moves in play (cut at its start with
  the user, the once-per-player memory the client's per session: T3c2b1 the combinations'
  questions, **done** 2026-12-08 (twelve recordings exact), T3c2b2 the moves in play (taken
  whole by the user), **done** 2026-12-08 (the held reads the `Host` seam's, `MCL-STUB-106`; the
  artifact cursor; twelve held recordings exact with it; `hero-artifacts.window.txt`)))); **T3
  done**; T4 the meeting and a garrison's exchange (cut at its start with the user: T4a a map
  garrison's exchange on T1c's army dialog, **done** 2026-12-09 (fifteen recordings exact, the
  exchange hosted in play as the army dialog), T4b the meeting (cut at its start with the user,
2026-12-09: T4b1 the screen as it opens and its status line, **done** 2026-12-09 (twenty-six
recordings exact; the line keeps the message buffer over a skill place past the hero's skills),
T4b2 its boxes and every move (cut at its start with the user: T4b2a the boxes and the portraits'
hero screens, **done** 2026-12-09 (twenty-seven recordings exact; the shared pictures the visited
hero's, the book "can't be traded", the buffer after a press; its follow-up the backpacks left as
drawn after a portrait's hero screen, two more exact, MCL-Q207), T4b2b every move and OK's close,
**done** 2026-12-09 (taken whole, the hero screen's parts shared; fifty-five recordings exact; the
frames over the window, the status line covered after a press, MCL-Q209 to Q211)),
T4b3 an ally's hero (cut at its start with the user, 2026-12-09: T4b3a its facts in the engine's
view and on the wire, `cross-lane` with the user's consent at T4b's cut, **done** 2026-12-09
(protocol v133; the visitor's owner sees them as the ally has them, the close ends them), T4b3b the
meeting with an ally's hero drawn, recorded and compared, **done** 2026-12-10 (taken whole; the
original's owner tests, gifts alone; twenty-six recordings exact; the engine takes a merge onto an
ally's stack, `cross-lane`, MCL-Q212 to Q215)), T4b4 the meeting in play, **done** 2026-12-10
(taken whole; hosted in place of its notice, the held reads of the hero dropped on;
`meeting.window.txt`))); **T4 done**; T5
  the spell book and the casts on the map (cut at its start with the user, 2026-12-10, into six;
  the information spells left to E12's increment 3, which binds them: T5a the book moved into
  `h3-ui`, **done** 2026-12-10 (`h3_ui::book`, the battle's draws its own, the battle unchanged);
  T5b the book's facts in the engine's view, **done** 2026-12-10 (a query asked as the book
  opens, `GameQuery::Book`, protocol v135; GAM-SPL-002); T5c the book on the map, cut in two by
  the user at its start (2026-12-10): T5c1 drawn with its boxes and the right button's, recorded
  and compared, **done** 2026-12-10 (thirty-two recordings exact; a damage spell's damage the
  engine's, `BookSpell::damage`, protocol v138, `cross-lane`; design §6.21), T5c2 in play through the `Host` seam,
  **done** 2026-12-10 (taken whole; the cast button and C and the hero screen's Spell Book, one
  memory per session, a cast closed and reported, `MCL-STUB-107`, `-108`; design §6.22,
  `book.window.txt`): **T5c done**; T5d the casts without a target, cut in two by the user at
  its start (2026-12-11): T5d1 every case that shows only the book's close and a box, recorded
  and compared, **done** 2026-12-11 (twelve recordings exact; Summon Boat's 336 free after its
  draw, the engine fixed, MCL-Q216, `cross-lane`; design §6.23), T5d2 Town Portal below
  Advanced, cut in two by the user at its start (2026-12-11): T5d2a its four refusals, recorded
  and compared, **done** 2026-12-11 (four recordings exact; design §6.24), T5d2b the cast that
  lands, cut in two by the user at its start (2026-12-14): T5d2b1 the landing (`hero_relocate`'s drawing read, built, recorded onto another town), **done** 2026-12-14 (`cast-portal-lands` exact; MCL-Q219 found and confirmed: the traveller learns nothing at the landing; design §6.25), T5d2b2 a caster's own town and the landing's learning (MCL-Q218 (a), MCL-Q219 (a), `cross-lane`), **done** 2026-12-15 (the engine's fixes; `cast-portal-in-town` exact; `cast-portal-guild` not kept, the book's Escape close to T5f; design §6.26); T5e the casts with a target and Town Portal's town list, **done** 2026-12-15 (taken whole by the user, built in two parts: Dimension Door's and Scuttle Boat's target dialogs, eight recordings exact, design §6.27; Town Portal's list from Advanced, `h3_ui::town_gate` shared with the Castle Gate, four recordings exact, design §6.28; MCL-Q220 (a) for T5f's engine); T5f the book
  and the casts in play, cut in two by the user at its start (2026-12-15): T5f1 the casts without a target in play, **done** 2026-12-15 (Fly, Water Walk, Summon Boat, Town Portal below Advanced and Visions through the session, the engine's answer drawn as a recording's; View Earth and View Air a notice, `MCL-STUB-109`; MCL-Q217 (b); the book's Escape close; `cast-visions`, `cast-disguise`, `cast-escape` exact, `book-casts.window.txt` 178 of 178 frames exact; design §6.29), T5f2 the casts with a target in play and MCL-Q220 (a)'s engine change, **done** 2026-12-16 (taken whole by the user: the targets by `GameQuery::CastTargets`, protocol v145, the refusal before them; `ADV-QUIRK-86` registered by `shared/e24-m6-t5f2-door-quirk`, the door onto the caster's own tile under `faithful`; the door's and the scuttle's dialogs and Town Portal's list in play, `MCL-STUB-107` lifted; `cast-door-own` exact; `book-targets.window.txt` 222 of 222 frames exact; design §6.30)): **T5 done**; T6 the other visit windows, cut by window with the user at its start (2026-12-16; the four the town shares first): T6a the Shipyard's boat dialog and T6b the University, taken together, **done** 2026-12-16 (`h3_ui::shipyard` and `h3_ui::university` for the town screen to host; eight and thirty recordings exact; `shipyard.window.txt` and `university.window.txt` exact; Escape over the town list and the target dialogs no longer play's quit; MCL-Q221 (a): `h3_heroes::university_slot` in the original's order, `cross-lane`; design §6.31, §6.32), T6c the map Tavern, cut with the user at its start (2026-12-17, MCL-Q222): T6c1 the tavern dialog with the week's rumour modelled in the engine first, **done** 2026-12-17 (T6c1a the engine's rumours, `cross-lane` adventure and server: `h3_game::rumour`, GAM-RUM-001 to -005, `GameQuery::Rumour` protocol v149, game state hash v51, `StreamId::RUMOURS` by the shared #1726, MCL-Q223: the original's three skews fixed in both rulesets, the Grail's terrain told, `TWN-STUB-25` lifted; T6c1b `h3_ui::tavern` and `h3_map_view::tavern` for the town screen to host, `TAVERN.BIK` on its clock, thirteen recordings exact, MCL-Q224 and MCL-Q225 (b) for play; design §6.33, §6.34), T6c2 the map Tavern in play, cut with the user at its start (2026-12-17) at the guild's button: T6c2a the dialog in play **done** 2026-12-17 (`crate::tavern_play`, the rumour by `GameQuery::Rumour`, `TAVERN.BIK` on its clock, the held view-only hero screen, Recruit → `TavernAnswer::Hire` with the hired hero on the map, the fixed profile for MCL-Q224 and MCL-Q225; the guild's button `MCL-STUB-110`; `tavern.window.txt` exact; design §6.35), T6c2b the guild's button at level 0 **done** 2026-12-17 (`Session::thieves_guild` by `GameQuery::ThievesGuild`, sub2's guild window made session-less (`thieves_play::Guild`) and hosted over the dialog with the clip paused, the level-0 still from a map Tavern exact twice, `MCL-STUB-110` lifted, `tavern.window.txt` exact; MCL-Q226 (a): the hero screen's right press with an artifact held kept as the original's; design §6.36): **T6c done**; T6d the market, cut by map object with the user at its start (2026-12-17): T6d1 the Trading Post **done** 2026-12-18 (`h3_ui::market` with the window's frame and screens 0 and 1 for the town screen to host, the kind and its screens parameters; `h3_map_view::market` on the engine's lots; `crate::market_play` on `Notice::Trade`; 47 recordings exact, `market.window.txt` exact; design §6.37), T6d2 the Freelancer's Guild **done** 2026-12-21 (taken whole by the user: screen 4 in `h3_ui::market` with the hero's army and its lots, kind 0's buttons for the town's guild; `MarketAnswer::Sell` through `crate::market_play` on `Notice::Trade`, a slot's right press its creature dialog held; 38 recordings exact, `guild.window.txt` exact; design §6.38), T6d3 cut by screen with the user at its start (2026-12-21): T6d3a the Black Market **done** 2026-12-21 (screen 2 in `h3_ui::market` with the stock and its prices, the town's Artifact Merchants' parameters; `MarketAnswer::Buy` through `crate::market_play` on `Notice::Trade`, an entry's right press its artifact's box held, no map market left on `Notice::Market`; MCL-Q227 (a): a refused purchase leaves the window as it was; the purchase's combination question `MCL-STUB-111`; 28 recordings exact, `black.window.txt` exact; design §6.39), T6d3b the town's artifact sale (screen 3) **done** 2026-12-21 (taken whole by the user: `Screen::SellArtifact` in `h3_ui::market` for the town screen to host, laid out from `MarketWindow::artifact_sales`; T-20 the place shown in play, the original's labels under `Bugs::Original`; MCL-Q228 (a): SoD's fifth misc position not shown; 47 recordings exact from a Dungeon's Marketplace; design §6.40): **T6d done**; T6e the Hill Fort **done** 2026-12-22 (`h3_ui::hill_fort`, `h3_map_view::hill_fort`, `crate::hill_fort_play`; no engine change; 39 recordings exact, `hill-fort.window.txt` exact; MCL-Q229 to MCL-Q231 (b): the original's three oddities not play's; design §6.41); in parallel from T6e on by the user's instruction (2026-12-21): T6f the Altar of Sacrifice **done** 2026-12-22 (`h3_map_view::altar`, `crate::altar_play` with its level-ups over the window; no engine change; 32 recordings of 201 shots exact, `altar.window.txt` exact; MCL-Q235 to MCL-Q239 answered and built; `MCL-STUB-115` new; design §6.43 to §6.45), T6g the view of the world **done** 2026-12-22 (View Earth and View Air cast in play: `h3_map_view::world`, `crate::world_play`; no engine change; `MCL-STUB-109` lifted, `MCL-STUB-120` and `-121` new; 35 recordings, 32 exact, MCL-Q248's button in the others; `world.window.txt` exact; MCL-Q245 to MCL-Q248 as built, MCL-Q249 (b) queued; design §6.46, §6.47), T6h the combination's question after a gain and the descriptions held over the creature dialog **done** 2026-12-22 (`h3_map_view::gained`, `crate::gain_play`; `MCL-STUB-111` and `-101` lifted, `MCL-STUB-125` and `-126` new; no engine change; thirteen recordings exact, `gain.window.txt` exact; MCL-Q255 answered (a); design §6.48, §6.49): **T6 done**; T7 a whole game **done** 2026-12-22 (five days, two humans, each window opened: 87 commands by the script, the same by hand in the window; design §6.55); T8 M6's
  closure: seven reviewers' 65 findings fixed, asked or stubbed and every branch merged 2026-12-22
  (design §6.50 to §6.54, §6.56), the hand test of the kit `m6a` passed the same day; T9 the review list's
  known differences made the original's (`docs/08-work-process.md`, "Faithful to the original"; `cross-lane`,
  protocol v161 and v162), five parts joined 2026-12-23 (the windows, the casts, the originals, the network
  game's meeting, `MCL-STUB-126`; design §6.57 to §6.61), then a second pull request the same day (protocol v166: the
  exchange screen's chat and the artifact held there on both screens, the facts of the engine and the wire, the waits for
  a sound, the book over the Altar, the own Shipyard from afar, each gain's question at its gift; §6.62 to §6.67),
  then a third (protocol v167: a swap with both backpacks full, a network host asked of its start's combination;
  §6.68, §6.69): **T9 done**; the user's hand test of the kit `m6b` passed 2026-12-23, and by his decision there the
  start's combination is asked in the game, first thing in each player's own first turn (§6.70, MCL-Q265, `MCL-QUIRK-100`):
  the user, the same day: "M6 closes upon the last merge". The specialists' Upgrade away from a town, found at the
  closure, built before it (§6.71): **M6 closed** 2026-12-28. Done tasks in full:
  [`E24-log-m6.md`](E24-log-m6.md); the design: [`E24-design-m6.md`](E24-design-m6.md) (§6).
- **Exit:** each window as recorded; a hot-seat game that opens each one through play, every
  command the engine's; no client table for a fact these screens show; M6's review list
  accepted; a hand test on the user's machine.

## M6's review list

**M6's** (compiled 2026-12-22 at its closure, T8, from the design notes §6.1 to §6.56 and the fixers'
reports; read with the user the same day, who accepted an entry only where it is the original's; brought to
that at T9, §6.57 to §6.69, and at the hand test of `m6b`, §6.70). "Not recorded": no capture of the original shows the case, ours follows the
reading of its code. **29 entries, no open question, seven stubs:**

- **The original's now, nothing left:** 2 to 6, 8, 10 to 13, 16, 19, 22, 23, 26, 27.
- **Other than the original's by the user's word:** 1 and 9 (an artifact on the pointer stays where it was
  picked up); in 3 a key let go under a held box, in 15 Scuttle Boat's pointer, in 18 an ally's own order, in 21
  the start's combination asked in the game.
- **What is left held by a stub** (named in the entry): 14, 20, 21, 25.
- **Of no original, or not shown there:** 7, 24, 28, 29.

**Every window**

1. **A turn's time running out with a window open:** the window closes by itself with its Cancel,
   nothing bought or cast, then the "Your time has expired" box. An artifact on the pointer stays
   where it was picked up *(the user, 2026-12-22, for every close: §6.57)* (§6.50; kit part 6).
2. *(settled at T9, §6.57: the windows offer nothing the game refuses, as the original's; the one purchase
   without room is MCL-Q227 (a)'s)*
3. **A box held by the right button** ends at that button's release or at a left press, which does
   nothing else (the original's, recorded at T9, §6.59; the town screen's own too since then). A key
   let go meanwhile lets its button go without a click; the original leaves it pressed (CLT-Q39 (b)).
4. **The creature in its dialog** moves over the hero screen, the army dialog, the meeting, the Altar
   and the Hill Fort, as the original's *(from the hire dialog too since T9, §6.57)* (§6.4, §6.54).
5. **No fade:** the windows open and close at once, the map standing still under them and drawn again
   at the close: the original's, recorded for ten kinds of window (T9, §6.59).
6. **The windows' hotkeys** are the original's letters, fixed in the code; only the spell book's can
   be changed in a player's key file *(Split's D built at T9, §6.57)* (§6.3, §6.11, §6.21, §6.52).
7. **Over a server** the spell book, a cast's targets, the Tavern's rumour and the Thieves' Guild wait
   for the answer and take no input meanwhile, Escape neither, with no sign of it. M6's windows were
   tested over a server; by hand the user played the meeting and the gifts there (the kit `m6b`'s parts 1 to 3; §6.22,
   §6.30, §6.35, §6.36).

**Hero screen**

8. **Dismiss:** after the yes the screen closes, the hero dissolves off the map with its sound, the
   lists and the minimap are drawn again and no hero is selected. The user confirmed it from memory
   (the kit `m6a`'s part 3, 2026-12-22); recorded and made exact at T9 (`dismiss`, §6.59).
9. **An artifact on the pointer** is the window's alone: the game gets one move, at the drop. A swapped
   artifact therefore stays, for the game, where the held one came from until it is dropped too, and
   a combination is asked before the move is made (§6.12 to §6.14).
10. *(made the original's at T9, §6.60: opened from a meeting, the army dialog or a garrison's exchange,
    its list of heroes takes every hero's moves)*

**Spell book and casts**

11. **The pages turn** with the original's animation, unless "Animate SpellBook" is off: made identical at
    T9 (§6.58). The battle's book too since 2026-12-28 (the client lane, #1834).
12. **After a cast** the map waits until the spell's sound has ended: made identical at T9 (§6.58; that Windows
    waits too is settled by the game's own sound library, MCL-Q289), as every other wait for a sound (a hot
    seat's turn, a building built); the player can turn them off as under HD (`wait_for_sounds`, §6.62).
13. **A cast refused for a reason the original has no box for:** none that a player can meet differs from the
    original (§6.58's table).
14. **Visions:** a right press on a monster and on a hero shows the original's popup, the numbers under
    Visions: made identical at T9 (§6.58; MCL-Q291). Every other tile's right press, and the lists', show
    nothing yet (`MCL-STUB-146`).
15. **After the cast:** Scuttle Boat's pointer gives way to the map's once the boat is sunk, as every
    other cast's (the original leaves it until the mouse reaches another tile: a slip, fixed in play
    by the user's word, MCL-Q290). After a jump, whether the hero
    "may still move" is the original's test since T9: its points against a step from its own tile (§6.66).

**Meeting**

16. **The Scholar's box** before the meeting (who taught and learned which spells, at most eight
    pictures): recorded at T9 and made exact (each list its highest level first; a spell above 57
    named and pictured one off, in every window; §6.59), with an ally's hero too (§6.67).
17. *(made the original's at T9, §6.57: a worn artifact swapped onto the other hero's combination that does
    not fit back on the giver; with both backpacks full it stays on the pointer until it has a place, §6.68, and
    nothing is lost at a close, as it can be in the original: MCL-Q211 (b), MCL-Q264)*
18. *(settled by the user, 2026-12-22: an ally's backpack turned at the meeting stays the ally's own order;
    his creatures' morale and its description the original's since T9, §6.57, §6.66)*
19. **In a network game** the meeting is open on both players' machines, as the original's: the arrow of
    who acts, the button that hands the action over, both giving their own hero's things, the chat between the
    armies, which every game has (Tab; T9, §6.61); an artifact on the acting player's pointer gone from its
    place on both screens.

**Altar, Hill Fort, view of the world, combinations**

20. **The view of the world** opens by V too, the plain view (made identical at T9, §6.58); the adventure
    options' button for it waits for that dialog (`MCL-STUB-7`; §6.46, §6.47). Its minimap marks the unexplored
    mines and towns as the original's since T9 (§6.67); its puzzle map's button (`MCL-STUB-121`) shows a notice yet.
21. **The question to assemble a combination after a gain** (a purchase, a pickup, a reward), answered
    yes in a market or before a level-up, is carried out once that window closes; nothing on the
    screen shows the difference. A new game's bonus artifact asks on the map, first thing in the first turn of
    every human whose bonus completed a combination *(the user at the hand test, 2026-12-23: over the loading
    screen, of the first human alone, it is a slip of the original's; MCL-Q265, `MCL-QUIRK-100`, §6.70)*. A beaten
    hero's artifacts ask over the battle since 2026-12-28 (#1834), in a hidden one nothing (`MCL-STUB-125`; §6.48).

**Tavern, markets**

22. **A hire at a map's Tavern** shows on the map as the dialog closes: the new hero on the Tavern's
    entrance facing right, the lists, the gold; the visiting hero stays selected: the original's,
    recorded at T9 (`tavern-hire`, §6.59).
23. *(made the original's at T9, §6.57: the rumour's leader by his own name; the offered hero's numbers were;
    a dismissed hero's visit bonuses end with its service: MCL-Q285 (a), `ADV-QUIRK-94`)*
24. **The Tavern's film** comes from the installation's `Data\Video.vid`; without it its place stays
    empty, told in play's report alone. Back from the Thieves' Guild or a held
    hero it goes on where it stood: the original's, recorded (§6.35, §6.36, §6.59).
25. **Markets:** *(a player sent resources is told by whom, as in the original, since T9, over an open window
    too: §6.60; a computer's requests not at all, `MCL-STUB-152`)*. With
    other packs' content: a creature the original does not know is left out of the
    Freelancer's Guild, a pair without a price trades nothing, a price of 0 shows "1/0" (§6.37 to
    §6.39).

**Army, hire, the map's visits**

26. *(made the original's at T9, §6.57: the army panel after each purchase, the resource bar at the close,
    recorded)*
27. **Small differences on the map,** gone at T9 (§6.59): a random dwelling has the one entrance of what
    it became; a game's record played back shows the Shipyard's dialog; the four elementals' frame on
    a RoE map was the original's already (only a RoE campaign has the neutral one).

**Never seen in the original, and formats**

28. **Not recorded:** Town Portal to an ally's town; Dimension Door from a boat. The rest is recorded
    since T9 and exact (§6.59): a RoE's and AB's map plays with Shadow of Death's hero screen, meeting
    and Altar, as the original's does; bad morale's and bad luck's boxes, a Spell Scroll's, an
    anti-magic garrison, Town Portal to the other level and with every town visited, a University
    visitor of eight skills, a press let go over another item. The status line names the item under
    the mouse again after a click, a drop or a press let go elsewhere (recorded; its cause not found
    in the code).
29. **Formats:** `clients/map/layouts/adventure.toml` has a table per window (pictures and fonts, the
    places in the code); an artifact's picture is found by its number in the pack, so a pack
    that reorders them shows wrong ones (a spell's by the original's number since T9); the server's answer on a cast's targets also carries
    the refusal shown before the target's dialog (§6.3 to §6.47; §6.30, protocol v145).

**Open questions (`docs/OPEN-QUESTIONS.md`, "Map client sub-lane 1")**

None blocks anything.

- *(MCL-Q264, item 17's swap with both backpacks full: one command, all of it or none; MCL-Q265, the start's question:
  in the game, at each player's own first turn; both by the user, 2026-12-23)*

- *(MCL-Q201, Q202, Q205, Q208 to Q211: answered by the user, 2026-12-22, `QUESTIONS-ANSWERED.md`; what
  they change built at T9, §6.57)*
- *(MCL-Q214, a team-mate's hero met in a hot seat: gifts alone; MCL-Q285, a dismissed hero's visits' bonus
  ends with its service, `ADV-QUIRK-94`; MCL-Q286, a swapped artifact stays where the dropped one came from;
  MCL-Q291, the owner sees its own hero's disguise: each answered (a) by the user, 2026-12-22)*
- *(MCL-Q287, a boat built at an own Shipyard clicked from afar: play shows the price on the resource bar at once,
  (b), by the user, 2026-12-23; the original's old numbers a drawing slip)*
- *(MCL-Q289, a cast holds the map until its spell's sound is over: (a), the original's wait, settled by the game's
  own sound library, 2026-12-22)*

**Open stubs of M6 (`docs/stubs.toml`)**, seven, all in the epic's "The last task":

- **MCL-STUB-7:** the kingdom overview, the quest log and the adventure options (dig, puzzle map, plain
  view of the world) show a notice; no milestone has them yet.
- **MCL-STUB-102:** a hero's biography written by the map's author is not shown (his type's, or his
  name); the engine's view lacks it.
- **MCL-STUB-103:** the Quest Log button does nothing on the hero screen and at the meeting.
- **MCL-STUB-121:** the view of the world's puzzle map button shows a notice.
- **MCL-STUB-125:** a beaten hero's artifacts that complete a combination ask nothing in a hidden battle;
  the hero screen's right press assembles them.
- **MCL-STUB-146:** a right press on the map shows a monster's and a hero's popup alone: no other tile's text,
  no town's or garrison's, none over the lists and the panels.
- **MCL-STUB-152:** a computer ally's requests for resources are not told; the engine makes none yet.

The town's market screens (the Conflux's button to the Artifact Merchants, a town's Freelancer's Guild)
were M7's T6e3's to host. No `missing` row of M6's in `docs/exe/sounds.toml`.

### M6's closure additions (2026-12-28)

The user's hand test of the kit `m6b`: parts 1 to 5 passed, part 6 as described, with the decision on the start's
combination (entry 21; the log's "M6 T9's hand test"). Two cases stay without a recording (entry 28: Town Portal to an
ally's town, Dimension Door from a boat), in the epic's "The last task" (L12). Looked over once more at the end: the
lane's inbox, the sub-lane's question block (none open), the stubs (each with its holder).

**Found there and built before the closure:** Gelu's and Dracon's Upgrade away from a town (GAM-MAN-004; design §6.71), told in
the inbox after the windows were built and on no list: the hero screen, the meeting, the army dialog and a garrison's
exchange as recorded, 32 recordings exact twice. Other than the original's by answers given: the price shows on the resource bar
at once (MCL-Q287 (b)), and a hot seat's team-mate's hero is offered none (MCL-Q214 (a), GAM-TEM-003). The Kingdom Overview's heroes
page has it with its screen (`MCL-STUB-7`).

**A loaded game** asks nothing of a start's combination (entry 21; §6.70): the original asks before the first turn, so none of its
saves holds the question. A player whose first turn comes only after a load is therefore not asked; the hero screen's
right press puts the parts together.

**Told on the closing day, not of M6's scope:** the visits that tell nothing in play (a Water Wheel, a Campfire, a Sea Chest, a Shrine
and others: their boxes, and their gains on the resource bar), from the user's hand test of the packaged client. They are the
adventure screen's finds (M4, M5), on no stub yet: "The last task"'s first item (L1).

**The user's word on the day** (2026-12-28, 22:23): "Close M6, but this lane is the first to finish out of the three client lanes
working on this epic, so a fresh session for this lane will take on all of the open items." The sub-lane goes on with "The
last task".

### M7 — the town screen (refined 2026-12-04, M7 T0, with the user; the sub-lane `map-client-sub2`; closed 2026-12-23)

The town screen and the windows of its buildings, in play's hot seat: each the original's, drawn
from the engine's view and answered with the engine's commands (E09's `TownCommand`s), where play
shows the town's notice today (`MCL-STUB-7`, narrowed per window).

- **Scope:** the town screen (the town's view: its background and the buildings standing,
  animated, each building's outline, name and right-click description; the panel below: the
  town's picture and name, the hall's and the fort's icons, the income, the garrison's and the
  visitor's bars with their heroes' moves (`TownCommand::Heroes`), the town list, the resource
  bar, Exit), opened from the map's three entries (the selected town's picture, the town clicked
  on the map, a hero's entry into a town) with `TownCommand::Open` (its Mana Vortex and its
  learning told), its music and sounds; the hall and its builds (`TownCommand::Build` with the
  hall's offer `GameQuery::TownOffer`, the new building shown); the fort's window; the Mage Guild
  with the spell book's purchase (`BuySpellBook`); the windows of the buildings only a town has
  (the Blacksmith and the Ballista Yard, `BuyWarMachine`; the Skeleton Transformer, `Transform`;
  every other building's description box); the Thieves' Guild's window (`GameQuery::ThievesGuild`,
  a Den of Thieves' `ThievesGuildSeen`: the town Tavern's and the map's); the town events' boxes at
  their owner's turn start (`TownEventFired`); M6's shared dialogs hosted from the town once
  merged (the recruit dialog through `Recruit`, the market through `Market`, the Tavern through
  `Hire`, the Shipyard through `BuildBoat`, the University through `University`, the creature
  dialog with Upgrade, the army's exchange and split on the bars, the hero screen); the inbox's
  notes for them (this sub-lane's queue). **Not in M7:** the Kingdom Overview (unplaced, M6 T0), a
  siege (the battle client's), live play (M8); the Grail's building and the Castle Gate, left out at
  T0, joined it once the engine had them (T6a, T6e4; the user).
- **Decisions (the user, M7 T0, 2026-12-04):**
  - **The scope** as above (the full town, the recommendation): the Thieves' Guild's window placed
    here (M6 left it unplaced; M6's Tavern dialog calls it once both are merged) and the town
    events' boxes; the Castle Gate, the Grail's building and the Kingdom Overview left.
  - **The static facts from the engine's ruleset:** a building's cost and requirements, a
    dwelling's growth, a war machine's price, the Transformer's table and the book's price are
    read from the engine's own `GameRuleset` (its town part: the packs the game's manifest checks
    by their hashes), as M5's facts audit reads a hero's class (its review list's row); no client
    table and no engine change. The dynamic facts from the view (`TownBuildings`,
    `TownOwnerFacts`, the garrison, the heroes), the hall's `TownOffer` and the events; a fact
    neither has is an `MCL-Q<n>` (this sub-lane's range) with a note in the town lane's inbox,
    built plainly meanwhile.
  - **Faithful first:** the original's town screen read and recorded first (T1), then drawn
    exact (T2), then in play (T3); each window after it in the same order inside its task.
  - **The shared dialogs M6's** (the parallel plan, confirmed at M6 T0): a window M7 reaches
    before M6 merges it keeps its notice, narrowed to it; hosting them is T6.
  - **T1 cut in two** (T1a the code reading, T1b the recordings); this session T0 and T1a, T1a
    cut again at its start into T1a1 (the town's view) and T1a2 (the panel), T1a2 taken whole
    (the user, at its start; the garrison bar M6 T1c shares read there).
- **Recorded and compared as M5:** the town screen and each window recorded under Wine by the
  harness (situations and sequences that open them: E09's town reads, `h3adv`'s town screen) and
  compared frame by frame; play's frames where a scripted game gives both the same commands.
- **Tasks** (this sub-lane's queue has each in full; each cut with the user at its start): T0, M7
  refined (**done** 2026-12-04: `E24-log-m7.md`, "M7 T0"); T1 the original's town screen read
  (T1a1 the town's view, **done** 2026-12-04: the log's "M7 T1a1", design §7.1 to §7.4, MCL-Q300,
  Q301; T1a2 the panel, **done** 2026-12-04: the log's "M7 T1a2", design §7.6 to §7.11) and
  recorded (T1b, cut by the user into T1b1 the stills, **done** 2026-12-04: the log's "M7
  T1b1", design §7.12, and T1b2 the sequences, cut by the user into T1b2a the harness's sequences,
  the view's and the panel's, **done** 2026-12-04: the log's "M7 T1b2a", design §7.13, and T1b2b
  the switches, Space, the closing and the music, **done** 2026-12-04: the log's "M7 T1b2b",
  design §7.13's "T1b2b"); T2 the town screen drawn and animated as recorded (cut by the user
  into T2a the view at the stills, **done** 2026-12-05: the log's "M7 T2a", design §7.14; T2b the
  panel at the stills, **done** 2026-12-05: the log's "M7 T2b", design §7.15, MCL-Q302; T2c the
  sequences, cut by the user into T2c1 the replay, the opening, the closing and the hover,
  **done** 2026-12-05: the log's "M7 T2c1", design §7.16, MCL-STUB-200; T2c2 the held boxes and
  the left presses, cut by the user into T2c2a the boxes of the panel's arrows, amounts and
  cells with the list's scroll, **done** 2026-12-05: the log's "M7 T2c2a", design §7.17, and
  T2c2b the description boxes, the quick view and the dwelling's popup, **done** 2026-12-05: the
  log's "M7 T2c2b", design §7.18, MCL-STUB-200 lifted; T2c3 a selection, Split, the switches and
  Space, taken whole by the user, **done** 2026-12-05: the log's "M7 T2c3", design §7.19);
  T3 the town screen in play (its three entries with `Open`, the town list, Exit, the music, the
  bars' heroes; cut by the user 2026-12-06 into T3a the screen read-only (cut again by the user at
  its partial end: T3a1 the two map entries, the switch, the closing and the music, **done**
  2026-12-06: the log's "M7 T3a1", design §7.20, MCL-Q303, Q304; T3a2 a hero's entry, the visit's
  boxes, play's frames against the recordings, taken whole, **done** 2026-12-06: the log's "M7
  T3a2", design §7.21, MCL-STUB-201) and T3b the bars' moves (taken whole, cut by the user at
  the map's side: T3b1 the moves recorded, modelled and played, the heroes' a notice in play,
  **done** 2026-12-06: the log's "M7 T3b1", design §7.22, MCL-STUB-202, -203; T3b2 the map
  learns the heroes' moves, then they play, cut by the user at its start: T3b2a the map told at
  the close, **done** 2026-12-06: the log's "M7 T3b2a", design §7.23; T3b2b the moves played,
  taken whole, **done** 2026-12-07: the log's "M7 T3b2b", design §7.24, MCL-STUB-203 lifted));
  T4 the hall and its builds (written in full at its start: T4a the code read, chosen by the
  user, **done** 2026-12-07: the log's "M7 T4a", design §7.25; T4b recorded, taken whole by the
  user, **done** 2026-12-07: the log's "M7 T4b", design §7.26; T4c drawn, cut by the user at its
  start: T4c1 the stills, **done** 2026-12-07: the log's "M7 T4c1", design §7.27, MCL-Q305; T4c2
  the sequences, taken whole, **done** 2026-12-08: the log's "M7 T4c2", design §7.28, TWN-BLD-003
  fixed cross-lane; T4d in play, cut by the user at its start: T4d1 the hall on the town screen in
  play, **done** 2026-12-08: the log's "M7 T4d1", design §7.29, MCL-Q305 answered (a) cross-lane,
  protocol v122; T4d2 the map's side and an ally's town, taken whole, **done** 2026-12-08: the
  log's "M7 T4d2", design §7.30, MCL-Q306 and MCL-Q307 answered, the gift into an ally's garrison
  cross-lane: T4 done); T5 the fort and the Mage Guild (written in full at its start: T5a the
  code read, taken whole by the user, **done** 2026-12-08: the log's "M7 T5a", design §7.31; T5b
  recorded, taken whole by the user, **done** 2026-12-08: the log's "M7 T5b", design §7.32; T5c
  drawn, cut by the user at its start: T5c1 the stills, **done** 2026-12-09: the log's "M7
  T5c1", design §7.33, 41 of 43 exact, the book's two with T5c2; T5c2 the sequences, taken
  whole, **done** 2026-12-09: the log's "M7 T5c2", design §7.34, the twelve and the book's two
  stills exact; T5d in play, cut by the user at its start: T5d1 both windows and the book bought,
  **done** 2026-12-09: the log's "M7 T5d1", design §7.35; T5d2 the hires, taken whole, **done**
  2026-12-09: the log's "M7 T5d2", design §7.36, MCL-STUB-7 narrowed to T6's buildings: T5
  done); T6 the town-only
  windows, the Thieves' Guild, the town events' boxes and M6's dialogs hosted (written in full at
  its start, cut by the user by window: T6a the town-only windows and the description boxes,
  taken whole for one session, T6a1 the code read **done** 2026-12-09: the log's "M7 T6a1",
  design §7.37, T6a2 recorded **done** 2026-12-09: the log's "M7 T6a2", design §7.38, T6a3 drawn
  **done** 2026-12-10: the log's "M7 T6a3", design §7.39, T6a4 in play **done** 2026-12-10: the
  log's "M7 T6a4", design §7.40, MCL-STUB-7 narrowed: T6a done; T6b the Thieves' Guild, written in
  full at its start (T6b1 read, T6b2 recorded, T6b3 drawn, T6b4 in play; T6b1 and T6b2 taken for one
  session by the user), T6b1 the code read **done** 2026-12-10: the log's "M7 T6b1", design §7.41,
  MCL-Q309, Q310, T6b2 recorded **done** 2026-12-10: the log's "M7 T6b2", design §7.42, eleven
  stills, T6b3 drawn **done** 2026-12-10 (taken whole): the log's "M7 T6b3", design §7.43, the
  eleven exact, T6b4 in play **done** 2026-12-10 (taken whole): the log's "M7 T6b4", design §7.44,
  the Den's window hosted over the map, MCL-STUB-7 narrowed: T6b done; T6c the town events' boxes, written in full at its start
  (T6c1 read, T6c2 recorded, T6c3 drawn, T6c4 in play; T6c1 and T6c2 taken for one session by the
  user), T6c1 the code read **done** 2026-12-10: the log's "M7 T6c1", design §7.45, T6c2 recorded
  **done** 2026-12-10: the log's "M7 T6c2", design §7.46, four sequences, T6c3 drawn cut at its
  start in two by its sequences (taken whole by the user, stopped at the seam), T6c3a the hot
  seat's three **done** 2026-12-11: the log's "M7 T6c3a", design §7.47, the lists a box over the
  cover shows, the first day's boxes after the start, T6c3b `turn-town-visit` **done** 2026-12-11:
  the log's "M7 T6c3b", design §7.48, a single game's start's boxes before its redraw, the visit's
  boxes: T6c3 done; T6c4 in play, cut by the agent by game and taken whole by the user, **done**
  2026-12-14: the log's "M7 T6c4", design §7.49, the boxes from the record's events, a single
  game's before its start's redraw and a hot seat's over its cover, MCL-STUB-8 narrowed to the
  first day (MCL-Q311): T6c done; T6d M6's dialogs merged, the market, the Tavern, the Shipyard
  and the University kept as notices until M6 merges them, written in full at its start (T6d1
  read, T6d2 recorded, T6d3 drawn, T6d4 in play; T6d1 and T6d2 taken for one session by the user),
  T6d1 the code read **done** 2026-12-14: the log's "M7 T6d1", design §7.50, T6d2 recorded
  **done** 2026-12-14: the log's "M7 T6d2", design §7.51, four sequences; T6d3 drawn, offered cut
  and taken whole by the user, **done** 2026-12-15: the log's "M7 T6d3", design §7.52 (the hero
  screen and the right presses), §7.53 (the Upgrade, the level-ups), the four sequences and
  `castle-morale` (MCL-Q312 settled by recording) exact; T6d4 in play, cut by the session in
  two parts and taken whole by the user, **done** 2026-12-15: the log's "M7 T6d4", design §7.54
  (the bars' dialogs: the portrait's hero screen, the right presses, the Upgrade, `MCL-STUB-202`
  lifted), §7.55 (the visit's level-ups from the engine's decisions, `MCL-STUB-201` lifted, a
  build's visit `MCL-STUB-205`): T6d done, **T6 done**); the inbox's E09 T90 read-in (the
  town screen's facts asked, `GameQuery::TownScreen`: the ship, the cells, the growth box's parts,
  `stub: MCL-Q303` lifted; `TownCommand::Switch` at each switch; MCL-Q308's dead `Close` dropped;
  MCL-Q300, -Q303, -Q304, -Q308 answered), chosen by the user before T7, **done** 2026-12-15: the
  log's "M7 T90 read-in", design §7.56; T7 a whole game, cut by the user at its start
  (2026-12-15) as M5's T7, the map a new two-human situation, day 8: T7a the game headless by a
  script (**done** 2026-12-15: the log's "M7 T7a", design §7.57; `game-play`, `town-game.txt`),
  T7b the same game in the window by hand (kept whole by the user; **done** 2026-12-15: the log's
  "M7 T7b", design §7.58; `town-game.window.txt`, the pointer over the hero list fixed), then the
  build's visit (`MCL-STUB-205`) its own task, T7c, cut by the user at its start (2026-12-15):
  T7c1 the original's builds with a visit recorded and the model's build show running them
  (**done** 2026-12-15: the log's "M7 T7c1", design §7.59; `hall-build-scholars`,
  `hall-build-stables`, `Screen::build_visit`), T7c2 play's host (the stub lifted) and T7c3 the
  town game's line, together (the user; **done** 2026-12-15: the log's "M7 T7c2 and T7c3",
  design §7.60; `MCL-STUB-205` lifted, `build-visit-play`, `town-build-visit`, the town game to
  day 9): **T7 done**;
  the inbox's E09 T92d read-in (`TWN-STUB-23`: a specialist's stack offered its specialty's
  target on the town's bars), chosen by the user beside T8, **done** 2026-12-16: the log's "M7
  E09 T92d read-in", design §7.61;
  T8 M7's closure (the reviewers, the review list, the kit `m7a`, a hand test; taken whole by the
  user at its start 2026-12-16, sub-agents used efficiently; T6e after it, M7 open until then):
  the reviewers and their fixes **done** 2026-12-16 (the log's "M7 T8", design §7.62: four
  reviewers, 25 findings, six fixers; `MCL-STUB-206`, `-207`); the checkpoint **done** 2026-12-16
  (the kit `m7a`, the review list read with the user) and its fixes **T8b done** 2026-12-16/17
  (the log's "M7 T8b", design §7.63); the kit `m7b`'s hand test and its fixes **T8c done**
  2026-12-21 (the log's "M7 T8c", design §7.64: a walked-in town's quick close keeps the town's
  track, a hero in and out of the garrison on one screen faces right); T6e cut by the user at its
  start (2026-12-21): T6e1 the town's Shipyard and the Conflux's University **done** 2026-12-21
  (the log's "M7 T6e1", design §7.65 to §7.68: four recordings exact, both play games exact,
  `MCL-STUB-208` the University on another player's turn); T6e2 the town's Tavern with its
  Thieves' Guild button, taken whole with `MCL-STUB-208` by the user, **done** 2026-12-22 (the
  log's "M7 T6e2 and MCL-STUB-208", design §7.69 to §7.72: two recordings exact, `town-tavern`
  exact, the University read-only on another player's turn; MCL-Q313 (c)); T6e3 the market's
  windows (the Marketplace, the Artifact Merchants, the Freelancer's Guild) **done** 2026-12-22 (the
  log's "M7 T6e3", design §7.73 to §7.77, six recordings exact, MCL-Q314 (b); Q315 (a), §7.88,
  protocol v159); T6e4 the Castle
  Gate, included by the user, **done** 2026-12-22 (the log's "M7 T6e4", design §7.78 to §7.81, three
  recordings exact, MCL-Q320 (b), Q321 (a)): **T6e done**; the leftovers (`MCL-STUB-206`, `-207` lifted,
  R8 (a), a review of T6e1 and T6e2 with its fixes) **done** 2026-12-22 (the log's "M7
  leftovers", design §7.82 to §7.84, MCL-Q325 open, Q326 (a)); R6 the Upgrade's offer asked of the engine,
  with the first day's facts, `cross-lane`, **done** 2026-12-22 (the log's "M7 R6", design §7.85,
  §7.86, protocol v158); T9 the review list's known differences made the original's (the user,
  2026-12-22: thirteen items and the nine never compared; four workers, `cross-lane` town and
  server) **done** 2026-12-23 (the log's "M7 T9" entries): the press, design
  §7.89 to §7.92 (the buttons the mouse holds, boxes by their buttons, a show's wait for its sound,
  the town list by the towns' tiles: MCL-Q38 (a), `MCL-STUB-216`); an ally's hero, §7.93 to §7.96
  (his bars, his garrison hero's screen, the guild's book, his visit's boxes: TWN-VEW-009, protocol
  v165, MCL-Q325 (b), Q330, Q331, `MCL-STUB-219` to `-221`); the comparisons, §7.97 to §7.101
  (MCL-Q334, Q335); the press's volume and the terrain's track, §7.102; the split dialog's typed
  digits, found at the join, §7.103; a computer's style in the Thieves' Guild (MCL-Q310, from E31's
  T7f4), §7.104; fifteen recordings exact;
  the user's hand test of the last kit `m7d` passed 2026-12-23: **M7 closed**. Done tasks in full:
  [`E24-log-m7.md`](E24-log-m7.md); the design: [`E24-design-m7.md`](E24-design-m7.md) (§7).
- **Exit:** the town screen and each window as recorded; a hot-seat game that builds, recruits
  and opens each window through play, every command the engine's; no client table for a fact
  these screens show; M7's review list accepted; a hand test on the user's machine.

## M7's review list

**M7's** (queued for its closure, T8). Read with the user 2026-12-16 (design §7.63): accepted but for
the entries named next, R1 and R2 each by itself, R3 to R9 fixed since (T8b, R6, R8). Its known
differences built as the original's at T9 (2026-12-22 to 23, design §7.89 to §7.103). What is
*provisional* below is inner structure, or was never recorded; no known difference is. **Still to
be read with him:** a show's wait, play's wake, T6d3 and T6d4's, T6c3b's visit, T6c4's and
the ally's hero.

- **Settled, their entries gone:** the closure's fixes, the hall's keys and held popup, the panel's
  picture after a build, a build's visit, the town-only windows' keys and right presses, the garrison
  hero's list frame (§7.97); the town's Tavern, the University, the market, the Castle Gate and the
  review's fixes of 2026-12-22 (§7.97 to §7.99); a specialist's Upgrade and the offers told (§7.85).
- **Other than the original's by the user's word:** an ally's visitor served by none of an own town's
  trades (E10 decision 24) and by its Castle Gate only in the original's profile (`TWN-QUIRK-29`), no
  book in an ally's town (R1), the Transformer at Cancel (R2), and MCL-Q302, Q306, Q309 (b), Q313 (c),
  Q314 (b), Q320 (b), Q321 (a), Q326 (a) (`docs/lanes/map-client/QUESTIONS-ANSWERED.md`); since
  2026-12-23, 17:10: MCL-Q301 (b) (the Mana Vortex's first second, §7.105), Q330 (a), Q334 (a), Q335 (a)
  (`docs/rules/quirks-map-client.md`).
- **Held by a stub:** `MCL-STUB-212` (a sent hero's old arrows on the map), `-216`, `-219`, `-220`
  (MCL-Q331 (b): an ally's quests, with the quest log). No question of M7's is open.
- **Built last:** the split dialog's typed digits over the town screen, on no list before (§7.103), a
  computer's style in the Thieves' Guild (T9's item 13, §7.104). Nothing of the list is left to build.

The entries:

- A show's wait for its sound (M7 T9, *provisional*, not recorded; design §7.91): the recordings run
  silent, so it is the code's, seen once in play with sound. The entry's other points, the press's
  volume, the held buttons, the Transformer's sound and the walk's terrain track, built as the
  original's (§7.89 to §7.91, §7.102).
- Play's wake by a dialog's deadline (M7 T8b, *provisional*; design §7.63): `Dialog::due()` (the
  town's `Screen::next_due()`, the recruit dialog's cards), the close's fade out on the host's
  time; the window games exact with more frames shown.
- A turn's first selection (M7 T8b; design §7.63, §7.97): a new game with no hero selects the player's
  own first town, the original the game's first, whoever's (read; the user, MCL-Q334 (a)).
- The town screen's table (M7 T1a1, *provisional*; design §7.1): `clients/map/town/base.toml` and
  `ab.toml`, per faction the background, the display pieces, the halls' companions and the
  pieces in the drawing order (building, DEF, place, outline), generated once from the
  executable's tables and kept as source; kept beside the map's asset tables at T2a, read by
  `h3_map_view::town` (design §7.14).
- The town screen's panel (M7 T2b, *provisional*; design §7.15): the layout
  `clients/map/layouts/town.toml` (the panel's items in `h3_ui::ui`'s format, `creature_frame`);
  `h3_map_view::garrison` (the bars' rules, shared with M6's army dialog; their places each
  dialog's layout's); `town::panel`'s facts and `town::still`'s (the stills' facts the kept
  items' numbers until T3 takes the engine's view); the town's name written as it is (MCL-Q302);
  the stills drawn with the map's arrow cursor at the kept pointer.
- The town screen over time (M7 T2c1, *provisional*; design §7.16): `town::hover` (the click map,
  the item that takes the mouse by the bit 2 as the kept states show it, the texts' facts) and
  `town::sequence` (`Screen`: the poll, then the inputs, then the clock in each millisecond; the
  numbers compared with the timelines; what it refuses as `Unmodelled` until T2c2 and T2c3); the
  eight hover keys (`map.town.special`'s 45 forms by `<faction>-<building>`; Split's and the bars'
  the garrison bars' `map.garrison.hint.*`); the resource bar's
  areas in the adventure layout; `h3-map-view town-frames` and `drawn`'s comparison of every
  frame ours writes with the recorded screen in effect; the cursor hidden through the fade.
- The town screen's boxes (M7 T2c2a, *provisional*; design §7.17): `town::sequence::Popup` (a
  box's text, creature and asked corner, `MessageBox::place_at` in `h3-ui` placing it as
  `message_box_layout` does) and the screen's held states (a box or a button held stops the
  frame steps; the mouse hidden while a box is held); `town::growth` (a cell's growth box: its
  parts from the engine's ruleset, the creature's growth and horde growth, the faction's hordes
  and Grail, the castle's share by the fort standing, with the week's total the kept cell's; the
  Statue's and the Legion's shares the engine's since §7.56); the keys
  `map.town.resource-help`, `.list-help`, `.growth-*`, `.fort-name` and `map.town.special`'s
  hordes; a list scrolled to towns no still kept drawn by their situation's pictures;
  `town-frames` reads the packs (`--packs`).
- The town screen's popups (M7 T2c2b, *provisional*; design §7.18): `town::describe` (what a
  building's right press shows, the description's name and text), `town::quick` (the quick view
  as the status window's town on `townqvbk.pcx`; a town no still keeps refused until T3),
  `town::dwelling` (`TownCreatures` from the engine's ruleset and the battle's asset tables, the
  popup's items from the executable's literals), `Shows` in `town::sequence` (no hover after a
  held popup's release; the press's −1); the hover names a dwelling's creature; the keys'
  descriptions `raw` (a key form's new `raw` in `h3-ui`'s catalogue); the kept part's `recruits`
  and `pond`.
- The bars' selection, Space and the switches (M7 T2c3, *provisional*; design §7.19): the garrison
  logic's texts and modes moved from M6's army dialog into `h3_map_view::garrison` (`Hints::army`
  and `Hints::town`, `Mode`, `Named`, `slot_of`; the town's last stack E09 T21's, the owner tests
  since §7.30 and §7.93); `town::sequence`'s `Town` and `Opening::after` (each change's facts given
  ahead: the original's kept live parts now, the engine's view at T3), the select and Split's mode
  (the moves refused until T3), Space by the facts after it, the switches (the new town's pieces at
  the input, the list's slots drawn again with the old place and arrows, the old screen faded out,
  the load at +150 with its hover's text, the end at +250, inputs during it queued since T9, §7.89),
  `Screen::over`; every message running the due frame step first (0x5D33B1), the closing's step
  unseen; the `music` lines (the town tables' `music`); `split` and `music` compared; the harness's
  live parts after each change (`<id>-live-<n>.toml`).
- The town screen in play (M7 T3a1, *provisional*; design §7.20): `town::shown::TownShown` (the
  facts the drawing and the model read, a still's or the view's), `town::played`, `h3-map-view`'s new
  dependency `h3-towns` (the engine's derivations); `town_screen::Kit` shared with `town-frames`;
  `town_play` hosted as a `dialogs::Dialog` (`busy`, `music` new); the timeline's `town_asked` and
  `close_town` (`Closing::select`); `Notice::TownWindow`'s text (the client's words). Built as the
  original's since: the heroes' own portraits and the list's order (§7.92; a town taken later
  `MCL-STUB-216`), presses, OK boxes and the input a switch holds up (§7.89, §7.90), the right button
  (§7.62), the learning at a switch (§7.56), no track asked at the close (§7.63).
- The town screen's heroes' moves in play (M7 T3b2b, *provisional*; design §7.24): the close's
  `TownAfter` from the engine's views at the opening and the close (`engine::town_after`), given
  at every town screen's close; a come hero's facing and sleep the original's since T8b and T8c
  (§7.63, §7.64); play's ids noting a come hero as the newest map hero on its tile; a refused
  heroes' move's box in play by the error's name.
- The hall and a building's dialog (M7 T4c1, *provisional*; design §7.27): the town table's
  `[faction.hall]` (slots, the faction's chain steps, `guild_top`, `name_dx`), the layout's
  `[hall]`, `[kingdom_bar]` and `[build]` (the cost's places by count; the cost items' ids 100 and
  110 on, the client's: the original's share 65535); `hall::Facts` by original id; the stills'
  facts the engine's but the treasury and the day's mark (the kept part's; the water the engine's
  view's since T4d1, §7.29).
- The hall over the town screen and the build's show (M7 T4c2, *provisional*; design §7.28): the
  opening's `HallKit` and the host's `HallFacts` (`Ask::Hall`, `Ask::Build`), the show's `Display`
  (the dissolve's eighths over the screen at its start), a flashed outline's name
  (`<outline>@<entry>.pcx`); the town's hover at the hall's end only where the mouse moved (a
  button's release moves it, §7.89); the replay's facts after a build play's with the panel's
  picture and list kept.
- The fort's window and the guild in play (M7 T5d1, *provisional*; design §7.35): no spell book's
  offer in an ally's town (the engine sells an ally's visitor nothing, TD-11; the original offers it;
  the user's, R1), an ally's visitor of an own town offered it as the original's (§7.94); the guild's
  spells the engine's draw, the fort's rows' groups from the viewer's own generator seeded by the
  time, a refused purchase told with the guild opened all the same.
- The hires in play (M7 T5d2, *provisional*; design §7.36): M6's recruit dialog split from its
  session (`recruit_play::Recruit`, the map's `Hosted` around it) and hosted by the town screen,
  its cards stepped at the screen's shared deadline from the viewer's own generator seeded by the
  time; a town's dialog closed after a purchase by the engine (MCL-Q308, §7.56); a horde's `Recruit`
  tried before its level's dwelling (the replay's order); no room its box, the dialog staying open
  (§7.63), any other refusal or a dialog that does not lay out told in the report only.
- The town-only windows in play (M7 T6a4, *provisional*; design §7.40): the Blacksmith's Buy
  tested on the view (as the book's offer), its facts after a purchase at its box's close; the
  Skeleton Transformer's work sent at Cancel (the original converts at Convert; the user's, R2) as
  the engine's commands in the agent's order (each given slot transformed in place, then the stacks
  gathered and placed, a `Split` exchanging two stacks of one creature).
- The Thieves' Guild (M7 T6b3 and T6b4, *provisional*; design §7.43, §7.44): the layout's
  `[thieves]` format, the window's facts' shape and the client's ids for the fill's id −1 items
  (`town::thieves`); in play the Den's window asked at its box's close and hosted over the map
  (`thieves_play`), a fact the view lacks closing it (told in the report). A computer's style is the
  engine's kind since T9 (MCL-Q310, design §7.104).
- M6's dialogs over the town screen (M7 T6d3 and T6d4, *provisional*; design §7.52 to §7.55): the
  replay's engine game begun with the kept facts (the replay host alone); a level given at once laid
  out from the view after the command; `close_levels`' default kept only for a level-up the screen
  could not lay out and for a screen that did not open. The luck under the Hourglass, the selection
  after a held window, a disabled Dismiss and two level-ups in a row the original's, §7.97; the
  Upgrade's offer the engine's, §7.85, its price on another player's turn the viewer's own treasury's
  (the user, MCL-Q335 (a)).
- The town screen's facts asked (the inbox's E09 T90 read-in, *provisional*; design §7.56): a
  server's late answer kept apart and the shown town renewed when it came changed (`Screen::renew`,
  not during a switch or under a purchase's box); the ship after a Shipyard's build from the answer
  asked after it (`town_build_effects` not read); the replay's engine game playing Red's `Switch`
  at its switches.
- A visit's boxes (M7 T3a2; design §7.21): each to the player it is for, built as the original's,
  §7.84 and §7.95 (MCL-Q325 (b)); left: a hot seat's ally's hero in a town an event builds in
  (`MCL-STUB-219`).
- The bars' windows' close (M7 T3b1, *provisional*; design §7.22): the split dialog's close the
  hover at no item, the status bar emptied (`Screen::window_closed`; recorded in
  `castle-split-bars`, the message the dialog's last not read).
- A building's visit at a town event's build (M7 T6c3b, *provisional*; design §7.48), the recordings'
  replay alone (play reads the engine's events, §7.49): the hero's marks and spell points not
  weighed, the Academy's experience its record's (the hero's Learning not applied), no garrison hero
  read; a timed event's box adding its resources as it opens (`Told::Before`).
- The town events' boxes (M7 T6c3a, *provisional*; design §7.47, `town::events::EventTowns`), the
  recordings' replay alone too: the Grail's building never forbidden (it changes no box, §7.63); a
  standard set's level-2 dwelling not drawn (the situations' sets are chosen ones).
- The town events' boxes in a single game (M7 T6c3b, *provisional*; design §7.48): the start's
  selection the original's since T8b (§7.63); the first box adding no resources when the facts were
  read under it (`Told::Before`, `turn-town-visit`'s adds none).
- The town events' boxes in play (M7 T6c4, *provisional*; design §7.49): `Painter::played_starts`
  laying them out as a recording's, a single game's before its start's redraw with no window or
  facing read (the window the turns before left); play's computers' turns out of sight draw none.
- An ally's hero on the bars (M7 T8, R3-3, and T9; design §7.93 to §7.96): a visitor's quick view and
  stacks' dialogs, the guild's book for him, an ally's garrison hero's screen built as the original's,
  but that the screen changes nothing (the user, MCL-Q330 (a)) and its Quest Log opens nothing until
  the quest log is built (MCL-Q331 (b), `MCL-STUB-220`). Not recorded: the close selects no hero for an
  ally's visitor.

### M7's closure additions (2026-12-23)

The user's hand test of the kit `m7d` passed in all six parts, nothing to fix (the log's "M7's closure"). Six
entries of the list above were never read with him singly ("Still to be read with him"). They **stand as built
until he says so**; none is a known difference from the original:

1. A show's wait for its sound (T9, design §7.91): after a building, a ship or a hire the town takes the next
   input once its sound has ended. The code's, never recorded with sound; `m7d`'s part 4 showed it.
2. Play's wake by a dialog's deadline (T8b, §7.63): the window wakes when the open dialog's next frame is due,
   and the close's fade out runs on the window's own time.
3. M6's dialogs over the town screen (T6d3 and T6d4, §7.52 to §7.55): a level-up that cannot be laid out takes
   the default skill, so that the game goes on. *Answered by the user (2026-12-23, 22:38): "Players should
   always get their rightful choice"; mended everywhere the same night, design-m7 §7.106.*
4. A building's visit at a town event's build (T6c3b, §7.48): the recordings' replay alone weighs neither the
   hero's marks and spell points nor its Learning; play reads the engine's events. *(Explained to him, 2026-12-23:
   nothing to do.)*
5. The town events' boxes in play (T6c4, §7.49): a single game's come before its start's redraw, no window and no
   facing read from the turns before; the computers' turns out of sight show none. *(Built since as the original's,
   2026-12-23: the last computer's window under them, design-m7 §7.107.)*
6. An ally's hero on the bars (T8 and T9, §7.93 to §7.96): the close selects no hero for an ally's visitor. Not
   recorded.

Items 1, 2 and 6: put to him on 2026-12-23, not objected to.

### M8 — live play against the server (refined 2026-12-05, M8 T0, with the user; closed 2026-12-30)

A whole game played on an `h3-server` by map clients, a human seat each, over E16's whole-game
wire (M5 to M7), set up through the original's Multiplayer → TCP/IP path.

- **Scope:** the game set up from the shell (TCP/IP's stage 2 against a server, the scenario
  screen as a network host or guest, Begin), the host's map transferred to the server at the
  start and revealed to each player as discovered; each seat's view live (the other players'
  moves in its sight as they happen), its battles over the wire, the server's turn clock, a
  dropped client's re-join, leaving seats and the game's end. Humans only (the server has no
  computer players on the map yet: E16's "What M5 left out"); accounts, ladders, the server
  browser and ranked play stay E28's.
- **Decisions (the user, M8 T0, 2026-12-05):**
  - **The entry: the original's TCP/IP path against a server** (the survey: design §8.1).
    Search asks the server's address, the rows list its whole games, Join takes a seat, Host
    opens the scenario screen as a network host: the single and hot-seat one (E27) re-applied, the
    guests' choices relayed through the server; Begin starts the game. A command line first (the
    tests, the kits). The shell's parts (`CLT-STUB-6`, the scenario screen) are the client lane's
    code: built by this lane in `cross-lane` pull requests, the client lane told.
  - **The map comes from the game's host:** its client provides the map (a file of its own, or a
    random map its local configuration generates: the original's generator, E14, or the
    project's, E30), transferred to the server at the game's start, saved there and distributed
    to the players as they discover it: the only way custom scenarios play through a server. The
    server's map offers stay (tests, ranked play).
  - **The pictures from the server first** (supersedes M5 T0's "the pictures later"): an ADR
    amending ADR-0020 point 8, with the server's acceptance of a host's map, before play over the
    wire; the import keeps the map's pictures, the wire reveals them as discovered, the view is
    built from them, the hot seat's too; the recordings keep their files (test tooling).
  - **The wire's gaps closed by this lane** in `cross-lane` pull requests, the user's consent per
    pull request (as M5 T11b2's `HeroSighted`): the decision views a seat's dialogs need
    (`SRV-STUB-5`), a hero's facts (`MCL-STUB-100`), and whatever else play reads from the engine
    in-process (T1's list).
  - **Other players' moves** are shown in each view's sight as they happen (the other-turn panel,
    Enemy speed), as a computer's are; in a hot seat after the viewer's cover (MCL-Q97 (b), the
    user 2026-12-05, built before T1 as M5's follow-up).
  - M5's rules hold: the engine and the server the only authority, the shell on top, no freeze
    for loading content.
- **Exit:** two map clients on one local `h3-server` play Judgement Day (humans only) from the
  game's creation to day 8: headless by script, and in the window by hand on the user's PC (kit
  `m8a`); each sees the other's moves in its sight live, the server's turn clock runs, a dropped
  client re-joins by its token, the battles (two humans' among them) run over the wire.
- **Tasks** (each cut with the user at its start; the queue holds the next in full): T1 the
  session's seam, no behaviour changed (a host's duties apart from a seat's reads; every
  in-process read of the engine's state listed); T2 the map from the host and its pictures from
  the server (the ADR draft for the user's acceptance, then the `cross-lane` builds: the import,
  the wire, the server's upload, the view); T3 the wire's gaps (`cross-lane`; the objects' own
  texts and guards among them since T2b3c, MCL-Q62 (a), Q84 (a)); T4 a headless
  client of a whole game (dial, create with the host's map or join, the content check, play by
  script, re-join, the seat's record); T5 the window's live play (the view fed from the
  connection, the others' moves live, the server's clock); T6 battles over the wire (a seat's,
  two humans'); T7 the entry (Host, Join, Search and the network scenario screen read and recorded
  under Wine, then built against the server; may become a milestone of its own at its start); T8
  drops, leaving seats, the game's end; T9 M8's closure (the reviewers, the review list, the kit
  `m8a`, a hand test). Done tasks in full: [`E24-log-m8.md`](E24-log-m8.md); the design:
  [`E24-design-m8.md`](E24-design-m8.md) (§8). **T0 to T5 done** 2026-12-05 to 2026-12-15 (their
  lines moved verbatim to [`E24-archive.md`](E24-archive.md), "M8's done tasks"; each task's
  record in the log's "M8 T…"). **T6** to **T9** as they stood on 2026-12-22 are there too; a line each:
  - **T6 done** 2026-12-17: battles over the wire: a seat's, a defended one, two humans', a level-up's
    own time, Auto Combat and Quick Combat (design-m8 §8.35 to §8.39; protocol v148).
  - **T7 done** 2026-12-22, the entry: **T7a** the original's read (§8.40), **T7b** the server's setup phase and
    the client's link (§8.41 to §8.45; v150 to v152), **T7c** the shell's stage 2 (§8.46), **T7d** the
    network scenario screen (§8.47), **T7e** Begin into play and the shell's `--online` (§8.48); MCL-Q113
    to Q117 answered, Q126, Q128, Q131 and Q140 too (2026-12-22), Q122 to Q125, Q127 and Q130 open;
    `CLT-STUB-6` narrowed.
  - **T8 done** 2026-12-22, drops, leaving seats and the end (the original's §8.49, the cases §8.50): **T8a**
    the session under play, **T8b** leaving, the eliminations and the ends, its step b7 on the server
    (v157); MCL-Q148 to Q151 answered by the user (2026-12-22, as built), Q146, Q147, Q152, Q171,
    Q172 and Q177 too (the same day); Q174 open.
  - **T9 done** 2026-12-30, the closure: seven reviewers and their findings' fixes 2026-12-22 (§8.51; R4-4 with M6's
    closure); the hand test of the kit `m8a` played to its end the same day, its findings fixed (§8.52 to §8.55); four looks
    since; the last answers (§8.71). The kit `m8-net` is not played (the user's agreement).
  - **T10 done** 2026-12-23, the known differences made the original's (19 items; §8.55 to §8.60; protocol v163).
  - **The second look** (the user, 2026-12-23): its seven points built the same day: six in §8.29, §8.53, §8.54 and §8.62,
    Load Game over the network in §8.63 (protocol v168). **T11 done** 2026-12-24 (MCL-Q336, §8.64).
  - **The third look** (2026-12-29): the others' walks live and a whole replay at one's own turn (§8.69), the cursor, a save's
    announcement, one entry for one game (§8.70; protocol v172), every timer waiting for its player's screen (§8.68). **The fourth**
    (2026-12-30, kit 7): no more issues.
- **The exit, met:** Judgement Day over a local `h3-server` headless by script (`clients/map/games/judgement-day.online*`), and by hand
  from the main menu to a game's end on the kit's own maps (`m8a`, 2026-12-22, and the looks after it; the week on Judgement Day by
  hand was left optional to the user); live moves, clocks, a re-join by token and two humans' battles in both (the log's "M8 T9").

## M8's review list

**M8's** (queued for its closure, T9; the seven reviewers' list of 2026-12-22 without what their
fixes and the user's answers settled, with the choices of T7b3 to T8b). Each item: what a player
or an operator meets, the original's, what was chosen (*provisional*), the recommendation.
**[LOOK]** marks the ten to read; the others are recommended as they are unless they say more.
**Of the questions named below** the user answered MCL-Q95, Q96, Q100, Q105, Q108, Q126, Q128, Q131, Q140, Q146,
Q147, Q152, Q167, Q168, Q171, Q172 and Q177 on 2026-12-22 (`QUESTIONS-ANSWERED.md`; what is built of them: `QUEUE.md`,
"E24 M8 T10", and "The last task"): his answer goes before the recommendation here (Q152's and Q167's differ).

*The map from its host*

1. **A host's map's bounds** (T2, T9; design-m8 §8.6, §8.10, §8.51): a file of 1 MiB, 4 MiB inflated (the
   largest shipped map: 0.5), no more heroes than the rules have, 256 towns; sent within 60 s, a
   piece at least every 10 s, one upload an address, four a server; a refusal names its kind
   only. The original sends any map.
2. **What the guests see of the host's maps** (T7b; §8.42, §8.43): the host's word until Begin, when
   the server compares the file and refuses another map. The heroes offered are not compared: a
   false list can show a wrong offer, never start a wrong game.
3. **What becomes of a custom map** (T2c3, T9; §8.9, §8.10, §8.51): its players can fetch it after the
   game. A game begun from the setup takes no spectators and its replay is never listed. The maps
   beside archived replays take 1 GiB for the listed and 1 GiB for the closed, the oldest going
   first; a client can still push others' replays out by their count, and `<data>/void/` has no
   bound. A shipped map saved again, or HotA's, counts as custom.
4. **Not in a network game** (T7c, T7d; §8.46, §8.47): Random Map (`MCL-STUB-50`: with E14's generator),
   a game from a save, a choice of the server's rules (the first listed is taken).

*What a seat is told*

5. **The map's texts** (T3b, T9; §8.12, §8.51): each cut at 4 KiB, 64 KiB a message (the longest shipped
   one is 1.3 KB). A guarded event's text and rewards are not shown (`MCL-STUB-14`).
6. **Another's hero come into sight** (T5b3; §8.21) faces right until its first step; one whose type is
   not told is not drawn. An ally's hero out of its town's garrison is missing until something
   shows it anew (the adventure lane's inbox).
7. **Every server game looks like a SoD map** on the hero screen (its background, the fifth misc
   slot), an RoE or AB map too: the wire does not name the edition (T5a; §8.19). *Better changed, small.*

*The others' turns*

8. **The look of another player's turn** (T5b2c1, T9 fm1; §8.24, §8.51): no shield over the minimap for a
   computer's turn, the cursor shown while a hero walks in sight, the turn's panel and music kept
   when you select a hero or a town; a command without a step in sight shown in the messages'
   order. Not read for a network game: compare with the kit `m8-net`.
9. **Your screens on another's turn** (T5b2c3, T9 fm2; §8.26, §8.27, §8.51): the changing controls off, as the
   original's. A town opened shows no visit's boxes, an army slot's press does nothing, the hall
   marks what *your* treasury can pay (MCL-Q105 (a): the original's would tell another's means). A
   waiting town screen closes when *any* town of yours is lost; a town taken in your own turn cannot
   be chosen from its slot until your next day.
10. **Allies** (T5b2c; §8.24, §8.25): an ally's meeting does not open its exchange screen on your machine
    and a click on an ally's town does not select it; the original does both. Not on the wire, no stub.
11. **The hot seat's replay of the others' moves** (your MCL-Q97 (b); the original replays nothing;
    design §5.50): after the cover, played as a computer's turn: its walk speed, its track, the busy
    cursor, hidden by Blackout Computer; kind 5 for a human with its sand and glass hidden.

*The clock*

12. **[LOOK] Turn time spent before you can play** (T5c, T9; §8.31, §8.37): the server starts your turn as
    the one before ends. Your own "time has expired" box (15 s), the others' walks still playing and
    a duel's result window come off it: 45 s of 60 were left in the runs. *Recommended:* MCL-Q167
    (b), your next turn closes the box once it stood 3 s; MCL-Q168 (b), the server waits, 15 s at
    most, for the view to begin the turn.
13. **[LOOK] A screen left open as your own time runs out** (T9's R4-4; §8.33): it stays open, its
    commands refused, the expiry's box only at its close; the original closes it at once. M6's closure
    fixes it for every screen (`map-client/e24-m6-t8-host`). *Recommended:* the hand test after its merge.
14. **Battle clocks as warnings** (T6b2; the original has none; §8.37, §8.55): since the second hand test no
    limit unless the server sets one; then in the chat over the battlefield, your own side's only, by
    the turn timer's schedule, again after an increment lifted it; one line of our words at the end.
    A host's own choice of a limit: MCL-Q190.
15. **A level-up's own 60 s** (T6b3; §8.38): warned of by the turn's words, seen once the dialog closed; at
    the end it closes with the server's choice and no box. The wait for another's level-up is built
    from a reading, its creature another each time (MCL-Q109 (a)). The setup has no place to set or
    show these times, nor the battle's.
16. **The turns' clock runs with every seat away** (T5c; R5-8): an outage of the server's network ends
    turn after turn until the game pauses after 30 minutes (`empty_game_ms`). *Better changed, small:
    no turn's time while no seat is held.*

*The chat*

17. **[LOOK] No chat in a battle** (T5b2c4; §8.30, §8.37): nothing can be typed there and the others' lines
    show when the map returns, though a duel holds both players for minutes; only what the
    connection does (a seat away, back) goes into the battle's log. The original's battle screen draws
    the chat and has an edit of its own (read in part). *Recommended:* the lines in the log at least.
18. **The chat's rules** (T5b2c4, T7d, T7e; §8.29, §8.30, §8.47): 1 to 126 characters, three lines a second,
    seats only, never recorded, no mute, no whisper in the setup. A ping is answered by the
    server under your own name (*recommended* MCL-Q131 (b): a word for the server). The map's chat
    opens with the lines of the wait at Begin alone (MCL-Q140 (a)). `MCL-STUB-36`: no cheat codes, an
    overlong line drawn cut, long lines counted as one.
19. **Names after a restart** (T7e; §8.48): the setup's names live in each client: one started again
    shows the colours'. *Better changed, small: the server keeps them.*
20. **Enter on the map** with nothing open does nothing; the original's moves the view (recorded, not
    read). *Recommended:* MCL-Q108 (a), read and built.

*The connection, leaving and the end*

21. **[LOOK] Each command holds the window for a round trip** (T5a; §8.19): a walk, a purchase, a battle's
    action wait for the server with the window standing still: unnoticed on one PC, felt from about
    100 ms, up to 60 s on a line gone silent. Against "no freeze". *Recommended:* as it is for the kit
    `m8a`, changed before play over the internet.
22. **[LOOK] A spellcaster waits for its turn** (T8a; §8.50): the aims ask the server for each spell's
    targets, ten a second: about two seconds with twenty spells, each turn. *Recommended:* MCL-Q171
    (b), one message for all targets, with the server lane's next protocol version.
23. **A lost connection** (T8a, T8b; §8.50; MCL-Q146, Q147; Q150 (a) answered by the user): the client dials again by itself until the
    server refuses, a line in our words at the loss and the return, commands refused meanwhile; the
    others hear who is away, for how long the seat waits (five minutes) and who is back, at each
    drop (MCL-Q177 (a)). The original ends the program and gives the seat to the computer at once.
24. **[LOOK] A choice open when a seat comes back to a new view** (T8a; `MCL-STUB-58`): after a server's
    restart, or with a client started anew, an open level-up, chest or School is answered for the
    player, the level-up with its first skill. *Recommended:* MCL-Q172 (b), the box at the view's start.
25. **[LOOK] A stopped game is lost after three days** (T8b; Save's stop itself answered by the user, MCL-Q148 (b)): a
    server's game has no save file: the host's Save pauses it for everyone (another's asks the host),
    any seat's return goes on. It pauses by itself 30 minutes after everyone left; after 72 hours it
    is void (`paused_game_ms`, the server lane's default), where the original's players go on weeks
    later. *Recommended:* 30 days or more by default.
26. **Main Menu and Quit give up the seat** (T8b; answered by the user, MCL-Q149 (a)), as the original's; the window closed, a
    crash or a cut line keep it five minutes. The tokens stay in `seats.toml` beside the pins, the
    file its owner's alone.
27. **Eliminated, or at the end** (T8b; §8.50): an eliminated player leaves (answered by the user, MCL-Q151 (a)); three winners'
    names join as "A, & B, & C" (*recommended* MCL-Q174 (b), mended); an ended game stays ten
    minutes for a seat away at its end; a town never seen has no name in a goal's box; a record shows
    no days left (`MCL-STUB-4`). The hot seat gained the eliminations' and the end's boxes with it.
28. **A battle whose other human leaves** is played on by the computer (MCL-Q152 (a)); the original undoes
    the turn, or counts it as a retreat.

*Battles*

29. **Attacked while waiting** (T6b1, T8a; §8.36, §8.49): no box and no cover, as the original; the view goes
    to the attacked hero only where no walk was in sight (the original's always does). A battle
    already over on the server is still played to you.
30. **Auto Combat over a server** (T6c; §8.39): the surrender offer's time running out retreats; its question
    may come once more after a server's restart; off between two humans, as the original's.
31. **Quick Combat** (T6c; §8.39; the result window's clip since §8.54): a hot seat's record lacks the
    question (`MCL-STUB-40`), the arrow under its boxes.
32. **Two sounds open since M5:** every battle starts with the same sound and track (*recommended*
    MCL-Q96 (a), varied); a track asked for as the window loses the focus still comes (MCL-Q95 (a)).

*The setup and the entry*

33. **[LOOK] The network screens were never compared with the original** (T7c to T7e; §8.46 to §8.48): Wine
    opens no session, so the list with rows, the scenario screen as host and guest, the chat, the
    waits and the corner windows are drawn from readings. *Recommended:* the kit `m8-net`'s 31 shots,
    at first the disabled bars, the system's mark, the names' columns.
34. **[LOOK] A newcomer re-seats everyone** while the host's options are closed (T7d): the colours given by
    the flags, and the towns and heroes chosen with them, are lost without a word, as in the
    original. *Recommended:* MCL-Q130 (b), the newcomer alone seated (one condition on the server).
35. **The Multiplayer dialog** (T7c; §8.46), as the original's meanwhile. *Recommended to change:* the line
    "Your IP Address:" names the server (MCL-Q122 (b)) and shows each time (Q123 (b)), the last of more
    than twelve games can be reached (Q125 (b)), a game not opened says so (Q127 (b)). *As built:* the
    connection types off without a name (Q124 (a)), Search opens that server's list (Q126 (a)), a
    server that is down leaves stage 2 open (Q128 (a)).
36. **The server's address** (T7c; §8.46): `--server` or `settings.toml`'s `[network]`, by hand, else Search;
    port 7878 unless given. No page to edit it.
37. **A choice shows once the server took it** (T7d; §8.47), a round trip later; a hero another colour picked
    is refused. The original applies it at once and trusts any machine.
38. **Leaving the setup and Begin** (T7b, T7d; §8.42, §8.44): a dropped connection leaves its slot; a guest
    without a colour is sent away at Begin (the original's), colours nobody holds are the
    computer's; a seating anew sets a moved player's town and hero to Random (ours).
39. **A computer-only colour as a human's seat:** refused in the setup, still allowed in a game made
    without it. *Recommended:* MCL-Q100 (a), refused there too.
40. **Names** (T7b, T7c, T9; §8.42, §8.46): 1 to 19 characters where the edit takes 20 (the last is cut:
    *better changed, small*); two alike allowed; a name is its player's word, an account's too; the
    host cannot empty a slot.
41. **Two waits without a true share** (T7b3, T7e; §8.45, §8.48): a guest has the whole list of 159 maps after
    about seven seconds; its loading bar at Begin stands still until all is there, and no "Sending
    data" window lies over the loading screen (the user's call, 2026-12-22; `MCL-STUB-54`).

*The server's operator*

42. **The times** (T7b, T8b, T9; §8.42, §8.50, §8.51): a connection that only lists games stays an hour, else 60
    s; a setup ends after 4 hours, or with a restart; it counts among the server's 16 games and an
    address's 2; 512 maps in a list; a turn's duration has no ceiling of the operator's.
43. **The rules for hosts' maps** (T2, T4; §8.6, §8.17): with none configured no one can host; computers see
    only their own side by default, where the original's see all; fixed seeds are for tests (a
    warning at the start); rules taken away or a stored map lost void their games.

*Older than M8*

44. **A click on a wandering monster's own tile** from farther than one tile showed no path (since E08): done
    2026-12-23 (design-m8 §8.62).

### M8's closure additions (2026-12-30)

**The user's hand tests:** the kit `m8a` to its end (2026-12-22), then four looks at what they found, the last kit 7: "no more issues"
(2026-12-30). The log's entries from "M8 T9 — the hand test of the kit `m8a`" on.

**His word on the last nine questions** (2026-12-30, 00:19): "All as recommended". Built: MCL-Q122 (b), Q123 (b), Q125 (b), Q127 (b)
(entry 35), Q130 (b) (entry 34), Q174 (b) (entry 27); kept: Q124 (a), Q187 (a), Q191 (a). Design-m8 §8.71.

**What the list's marked entries came to:** 12, 14 and 15 every clock waits for its player's screen (§8.56, §8.68); 13 every screen
closes as the original's; 17 the chat in a battle (§8.55); 21 a walk no longer holds the window (the last task's L7), any
other command still does for its round trip (L13); 22 a turn's targets in one query (§8.56); 24 the open choice asked at the view's start (`MCL-STUB-58` lifted; a
town's own window: `-93`); 25 a game saved and loaded by its host (§8.63); 33 the kit `m8-net` **not played**, by his
agreement; 34 a newcomer alone seated.

**Found at the closure, in the inbox:** the transfer's two windows had been read swapped (told 2026-12-22): the original has a
dialog in the middle of the loading screen, ours none (`MCL-STUB-54`, its text mended; §8.71).

**Its stubs** each with a holder: the epic's "The last task", L13.

### M8's done tasks (moved from the epic's M8 section, 2026-12-10, M8 T5b1)

Its tasks' lines as the epic file held them until T5a:

**T0 done** 2026-12-05 (the log's "M8 T0").
  T1 cut in two by the user (2026-12-05): **T1a done** 2026-12-05 (the inventory, design §8.2;
  MCL-Q98); **T2a done** 2026-12-05 (the ADR draft `adr-drafts/0020-amendment-map-from-host.md`,
  accepted by the user; its builds T2b, the pictures over the wire, and T2c, the host's map on the
  server); the log's "M8 T1a and T2a". **T1b done** 2026-12-06 (kept whole by the user: the
  seam in code, `h3_map_client::host`'s `Host` and `Local`, the seats' turn and battle read from
  their frames; the log's "M8 T1b"). T2b cut by the user (2026-12-06): the ADR's `shared/` pull
  request (#1474), **T2b1 done** 2026-12-06 (`h3_map::pictures`, the picture layer beside the
  import, `cross-lane`; the log's "M8 T2b1"), **T2b2 done** 2026-12-06 (the pictures over the
  wire, protocol v113, `cross-lane`; the log's "M8 T2b2"). T2b3 cut by the user (2026-12-06):
  **T2b3a done** 2026-12-06 (the hot seat pictured, `ToldArt` from a view's pictures,
  `cross-lane`; MCL-Q99 (a); the log's "M8 T2b3a"), T2b3b (the view built on them) cut by the
  user (2026-12-06): **T2b3b1 done** 2026-12-06 (the wire's map order, protocol v115,
  `cross-lane`; the log's "M8 T2b3b1"), **T2b3b2 done** 2026-12-07 (kept whole by the user: play's
  view on its told objects, no map file in the live calls, design §8.4; the log's "M8 T2b3b2"),
  **T2b3c done** 2026-12-07 (the user's cut: the names now, `MCL-STUB-27` lifted, the hero looks
  holding them; the objects' texts to T3, MCL-Q62 (a) and Q84 (a), `MCL-STUB-28`; design §8.5;
  the log's "M8 T2b3c"): **T2b done**. T2c cut in three by the user (2026-12-07): **T2c1 done**
  2026-12-07 (the server accepts, stores and journals a host's map in-process, `cross-lane`;
  `MCL-STUB-29`, `-30`; design §8.6; the log's "M8 T2c1"), T2c2 cut in two by the user
  (2026-12-08): **T2c2a done** 2026-12-08 (the upload over the wire, protocol v118, `cross-lane`;
  `MCL-STUB-29` lifted; design §8.7; the log's "M8 T2c2a"), **T2c2b done** 2026-12-08 (kept whole
  by the user: the rules for hosts' maps in the lobby's `Games`, protocol v119, `cross-lane`;
  design §8.8; the log's "M8 T2c2b"): **T2c2 done**. T2c3 cut in two by the user (2026-12-08):
  **T2c3a done** 2026-12-08 (the shipped maps' table, the base game's 161 copies, and what keeps a
  stored map: a custom map beside its archived replay, `cross-lane`; `MCL-STUB-30` lifted; design
  §8.9; the log's "M8 T2c3a"), **T2c3b done** 2026-12-08 (kept whole by the user, the map's
  bytes whole in one frame: a custom map's fetch after its game, protocol v121, `cross-lane`, and
  `06-security.md`'s rules in a `shared/` pull request; design §8.10; the log's "M8 T2c3b"):
  **T2c done**. T3 cut in five by the user (2026-12-08; design §8.11: T3a the decision views,
  T3b the objects' texts and a guards' question's first stack, T3c a hero's facts, T3d what a
  battle leaves, T3e the fold's other gaps; Auto Combat, MCL-Q98, T6's): **T3a done** 2026-12-08
  (the session's `GameDecision`, the user's shape over the engine's part events, protocol v123,
  `cross-lane`; `SRV-STUB-5` lifted; design §8.11; the log's "M8 T3a"). **T3b done** 2026-12-08
  (kept whole by the user, the texts from a session layer beside the pictures: the map's texts
  with their offers and events and a guarded artifact's first stack, protocol v126, `cross-lane`;
  `MCL-STUB-28` lifted; design §8.12; the log's "M8 T3b"). **T3c done** 2026-12-08 (kept whole by
  the user, the session frame: an own hero's facts told when they changed, derived again only when
  what they are made of changed, protocol v127, `cross-lane`; `MCL-STUB-100` lifted; design §8.13;
  the log's "M8 T3c"). **T3d done** 2026-12-09 (kept whole by the user, the session frame: an own
  hero's army told when it changed, protocol v129, `cross-lane`; the hot seat and the record player
  read it; `SRV-STUB-9` lifted; design §8.14; the log's "M8 T3d"). T3e cut by the user
(2026-12-09): **T3e1 done** 2026-12-09 (the session frame: an own hero's details told when they
changed, protocol v130, `cross-lane`; `SRV-STUB-7`, `-8` lifted, `-6` narrowed to a tavern's
heroes; the hot seat's `Told::Ended` retired; design §8.15; the log's "M8 T3e1"); `SRV-STUB-10`
deferred by the user until a view needs it: **T3 done**. T4 cut in three by the user (2026-12-09:
T4a the seat over a connection, T4b Judgement Day by script over the wire, the creator naming the
computer's colours, T4c a re-join and the seat's record): **T4a done** 2026-12-09 (the `Host` over
a server's connection, the seats' side generic over its host, `h3-map-view connect` with a plain
player; `MCL-STUB-31`; design §8.16; the log's "M8 T4a"). **T4b done** 2026-12-09 (kept whole by
the user: the creator names the computer's colours, built as the original's scenario screen builds
them, protocol v132, `cross-lane`; the operator's pinned seeds, ADR-0018 point 8 amended; the
script over the wire, a battle numbered by the connection, `MCL-STUB-31` narrowed to Auto Combat;
two clients play Judgement Day to day 8 on a local `h3-server`, the runner
`clients/map/games/judgement-day.online.sh`; design §8.17; the log's "M8 T4b"). **T4c done**
2026-12-09 (kept whole by the user: a seat's queries take no number, so that its record is
`h3-server record`'s; the join fetches the seat's record, a drop re-takes the seat by its token,
what it missed from the record; `connect --drop --record`, the seat's record checked against the
server's byte for byte; `MCL-STUB-32`; design §8.18; the log's "M8 T4c"): **T4 done**. T5 cut in
three by the user (2026-12-09: T5a the window on a connection, T5b the others' moves live, T5c the
server's clock, a re-join and the record in the window; the queries asynchronous): **T5a done**
2026-12-09 (play's view generic over the host, the queries sent without waiting, End Turn waiting
through the others' turns, `h3-map-view connect --window`; `MCL-STUB-33`; design §8.19; the log's
"M8 T5a").

Its lines from T5b to T5c3, as the epic file held them until T5c3 (moved 2026-12-15, M8 T5c3):

T5b cut in two by the user (2026-12-10: T5b1 the others' turns
grafted live, T5b2 a seat joined in another's turn and the waiting view's input): **T5b1 done**
2026-12-10 (an open turn grown by the timeline as its walks come, nothing taken before its
graft's millisecond; the window's graft while it waits; design §8.20; the log's "M8 T5b1"); the
user's addition **T5b3 done** 2026-12-10 (kept whole by the user: a hero come into sight since
the start walks with its look, added to the map as its walk begins, in every record; MCL-Q53
(c) left for a hero whose type is not told; `MCL-STUB-34` lifted; design §8.21; the log's "M8
T5b3"). T5b2 cut in three by the user (2026-12-10: T5b2a a seat joined in another's turn opens
its view at once, T5b2b the original's waiting turn read, T5b2c the waiting view's input
built): **T5b2b done** 2026-12-10 (docs only: the input taken on every turn not played here,
each handler's test of another player's turn; MCL-Q101, Q102; design §8.22; the log's "M8
T5b2b"); **T5b2a done** 2026-12-10 (a server's seat opens its view once the game runs, in
another player's turn at once, waiting through it; a command over the wire waits for its
`GameTurn`; design §8.23; the log's "M8 T5b2a"). T5b2c cut in four by the user (2026-12-10:
T5b2c1 the map's own input, T5b2c2 the screens' gates read, T5b2c3 the screens on another's
turn, T5b2c4 the chat over the server; MCL-Q101 (b), MCL-Q102 (a)): **T5b2c1 done** 2026-12-10
(a server's view takes the map's own input on another's turn, `Hosted::others`: the scrolls,
the clicks select for the viewer alone, four buttons disabled, Next Hero the viewer's own;
design §8.24; the log's "M8 T5b2c1"); **T5b2c2 done** 2026-12-10 (kept whole by the user; docs
only: the screens' own tests of another's turn, the network listener's hold while a dialog
runs, a kept message closing it; MCL-Q103 (a), Q104 (b); design §8.25; the log's "M8 T5b2c2"). T5b2c3 cut in three by the user (2026-12-10: c3a the hero
screen, c3b the town screen, c3c a kept message closing a screen): **T5b2c3a done** 2026-12-10
(the hero screen asked on another's turn, its changes disabled; design §8.26; the log's "M8
T5b2c3a"); **T5b2c3b done** 2026-12-11 (kept whole by the user; the town screen asked on
another's turn, its changes disabled, a hire read-only from the view; MCL-Q105; design §8.27;
the log's "M8 T5b2c3b"); **T5b2c3c done** 2026-12-11 (kept whole by the user; a kept message
closes the screens, their windows and the map's boxes on another's turn with their cancel,
the session read on under them; design §8.28; the log's "M8 T5b2c3c"): **T5b2c3 done**. T5b2c4
cut in two by the user (2026-12-14: T5b2c4a the reading and the wire, T5b2c4b the window):
**T5b2c4a done** 2026-12-14 (the original's chat edit, lines, whispers and ping read; the chat
over the server, protocol v140: `Say`, `Said`, `BadLine`, the session's relay, the headless
client's `say` and `heard`; MCL-Q106, Q107; design §8.29; the log's "M8 T5b2c4a"); **T5b2c4b
done** 2026-12-14 (kept whole by the user; the chat edit, the players' and system lines, the
wire's lines, whispers, ping and turn line in the window; `chat-typing`, `chat-expiry` exact;
MCL-Q106 (b), Q107 (c), MCL-Q108; design §8.30; the log's "M8 T5b2c4b"): **T5b2c4 done**, so
**T5b2** and **T5b done**. T5c cut in three by the user (2026-12-14: T5c1 the server's clock in
the window, T5c2 a drop and re-join there, T5c3 the runner; a level-up's own time T6's,
`MCL-STUB-37`): **T5c1 done** 2026-12-14 (the game's clock from the lobby's list, the timer
placed by the server's time left, an expiry each turn, the heard lines kept for the window's
check; `cross-lane`: the session tells no clock before a seat's snapshot; design §8.31; the log's
"M8 T5c1"); **T5c2 done** 2026-12-15 (kept whole by the user; a drop and re-join in the window,
the seat's own drop, the view living on, `MCL-STUB-38`; two older defects of the window's check
found; design §8.32; the log's "M8 T5c2"); the agent's addition **T5c's check done**
2026-12-15 (taken before T5c3 by the user: the replay's grafts kept in the window's start for
its headless check; a quiet seat's keep-alive against the server's idle timeout; design §8.33;
the log's "M8 T5c's check"); **T5c3 done** 2026-12-15 (kept whole by the user; the runner:
Red's window by mouse and keys against a headless Blue on a local server, timed turns, the drop,
the expiry, the chat heard, the records and the journal checked, `judgement-day.online.window.sh`;
design §8.34; the log's "M8 T5c3"): **T5c done**, so **T5 done**.

**T6 to T9** as the epic's M8 section held them until 2026-12-22 (moved verbatim at M8 T8b):

**T6** cut in three by the user (2026-12-15): **T6a done**
  (the seat's own battle in the window against monsters in its turn, the turn's timer the
  server's; design-m8 §8.35); **T6b** cut in three by the user (2026-12-15): **T6b1 done** (the
  server's computer attacking a waiting seat: the defended battle in the waiting window, no box
  and no cover as the original's network game; design-m8 §8.36); **T6b2 done** (two humans'
  battle in both windows, the attacker's turn timer stopped through it, each side's chess clock
  shown as warnings in its battle's log, `cross-lane`: the battle client's host line; design-m8
  §8.37); **T6b3 done** (a level-up's own time, its warnings in the chat and its run-out the
  server's default, and the wait for another's as the original's: its box; the turn's timer held
  through both; `MCL-STUB-37` lifted; design-m8 §8.38); **T6c done** 2026-12-17 (kept whole by
  the user, `cross-lane`: Auto Combat over the wire, the server deciding for a human's side as the
  original's computer with its retreat question; Quick Combat as the original's mark, the
  player's setting in the game's state, a hidden battle played by its host in both hosts, its
  boxes and result window over the map; protocol v148, game state hash v50; `MCL-STUB-31`
  lifted, `-40`, `-41` new; runner `quick.online.window.sh`; design-m8 §8.39): **T6 done**. **T7**
  cut in five by the user (2026-12-21, kept in M8; the queue's T7 entry): **T7a done** 2026-12-21
  (the network entry read whole, design-m8 §8.40; its setup phase proposed for the server, §8.41;
  recorded under Wine 9.0 as far as its DirectPlay goes, `net-host` and `net-search`, the rest by
  the hand kit `m8-net` on the user's PC; MCL-Q113 to Q117); **T7b** cut in three by the
  user (2026-12-21; MCL-Q113 (a), Q114 (a)): **T7b1 done** 2026-12-21 (`cross-lane` server: the
  setup phase's wire and server, Begin aside; protocol v150; design-m8 §8.42); **T7b2** cut in two by the user:
  **T7b2a done** 2026-12-21 (the game made from the setup and the host's file, off the wire;
  §8.43), **T7b2b done** 2026-12-21 (Begin on the wire: the setup becomes the whole game on its
  own thread and connections; protocol v151; §8.44): **T7b2 done**; **T7b3 done** 2026-12-22
  (`cross-lane`: the client's setup link, `connect --host` and `--join`, a runner of two headless
  seats through the setup to day 2; §8.45): **T7b done**. **The rest of M8 in parallel, whole** (the
  user, 2026-12-22; the queue): T7c stage 2, T7d the network scenario screen, T7e Begin into play,
  T8 and T9. **T8** cut in two: **T8a done** 2026-12-22 (the session under play: battles in a row, a
  lost connection dialed again, a re-join inside a battle, the view opened again; `cross-lane`;
  `MCL-STUB-32`, `-38`, `-39` lifted; §8.50; the original read, §8.49), T8b (leaving and the end) next.
  **T9**: the review and its **fixes done** 2026-12-22 (`cross-lane`: a host's map stored by its
  SHA-256, the whole journal's format 3, the setup phase and the session's findings, protocol v152;
  the running map's told facts, the others' turns and the view's clock; R4-4 with M6's closure;
  §8.51); left the kit `m8a`, the hand test and the closure.

**M8's queued review list** until 2026-12-22 (moved verbatim at M8 T8b; merged into the list of the
epic's "Review lists"):

- Another human's moves at a hot seat's hand-over (MCL-Q97 (b), M5's follow-up, *provisional*;
  design §5.50): the viewer's cover first (`Cover::replay`, made of the live part), the turns its
  view missed played after the wait as a computer's (its walk speed, Blackout Computer hiding
  them, a computer's music track, the busy cursor), kind 5 for a human with its sand and glass
  hidden; the clock from the viewer's start after them; a hero sighted in another's turn standing
  on its sighting tile from the view's start; the timed events' boxes (none in play yet,
  `MCL-STUB-8`) to go after the replay once read.
- Another player's turn in a server's view (M8 T5b2c1, *provisional*; design-m8 §8.24): no shield
  for a computer's turn (the original's network game draws it at its start until the next minimap
  draw); the cursor shown through the walker's seen steps (`network_map_message` not read); the
  status window keeping the turn's panel and the turn's music playing on when the viewer selects a
  hero or a town (`hero_select` builds the window and plays the terrain's music, not read on such
  a turn); a box or a hosted dialog the viewer opens holding the turn until it closes.
- A battle's chess clocks shown (M8 T6b2, *provisional*, the user's choice of warnings only;
  design-m8 §8.37): a deviation, the original has no battle clock (SRV-Q31, SRV-Q32). Each window
  warns for its own side's clock alone, by the turn timer's schedule with the allowance's base as
  the limit (3 minutes: 2.2 minutes, 44, 9 … 1 seconds), the turn timer's texts after "<SYSTEM>:"
  and `timeover.wav`, in the battle's log (a host's line, `cross-lane`: `Hosted::say`); a warning
  again past a point an increment lifted it above; one line of the client's own words at its
  run-out ("Your time has expired.  The computer plays your side."); no visible clock, the other
  side's not shown. And the server's turn timer resumed at the battle's end, the result window's
  time counted (the original's pause holds through it).
- A level-up's own time and the wait for another's (M8 T6b3, *provisional*; design-m8 §8.38):
  the level-up's warnings are the turn timer's texts ("… remaining in your turn") by its
  schedule from the server's level-up time (the user's choice; the original's dialog runs on the
  turn's time, its warnings the turn's), heard by the chat at their time and shown at the map's
  next draw; its run-out closes the dialog with the server's offer and no box. The wait's box is
  built from a reading alone (no recording of a network game): its layout, its creature's walk
  every 200 ms drawn at its canvas and not cut (h3-ui's `Draw::Placed`, a common crate's
  addition), the creature drawn from the window's clock (MCL-Q109).

### The last task's lists of L1, L2, L3, L5, L7 and L8 to L10 (moved from the epic, 2026-12-29, verbatim)

**L1 — The visits that tell nothing** (the user met it in his hand test of the packaged client, 2026-12-28)

| Item | Id | Size | Needs | Source |
|---|---|---|---|---|
| The boxes and the gains of 17 classes of objects (a Water Wheel, a Campfire, a Sea Chest, a Scholar, a Shrine, a Witch Hut, …): no box in play, the resource bar too low until the next turn or a town screen's close | none | large | client | `sub1/QUEUE.md`, L1: the table, the reasons, the proposal (a63b8c557) |
| The mouse-over's visited marks: an asked object's, a Keymaster's Tent's, one a battle drops | `MCL-STUB-23` | medium | client | M5 |
| A mine's sound at a revisit after its guards are beaten | `MCL-STUB-25` | small | client | M5 |

**L2 — The computers play in a local game** (today every computer's turn is ended at once: a single game has idle opponents)

| Item | Id | Size | Needs | Source |
|---|---|---|---|---|
| The computers' turns hosted: `h3_sim::computer::Host` in `h3_map_client::host`, fair by default, the faithful one an option; its memory in the save; the unowned battle sides by the same host | `MCL-STUB-5` | large | client; the save is the client lane's (`h3-client`'s `save.rs`; its `CLT-S2` waits for this) | `sub1/QUEUE.md`'s inbox, 2026-12-08 and 2026-12-22 (E31 T5c, T7e) |
| A computer's attack on a human in play's window | `MCL-STUB-13` | medium | client, with the above | M5; `E24-design.md` §5.34 |
| The computers' music, its fall and return at a new day | `MCL-STUB-5` | small | client, with the above | `E24-design.md` §5.48 |

**L3 — The right mouse button on the adventure screen** (the audit's largest gap)

| Item | Id | Size | Needs | Source |
|---|---|---|---|---|
| Every other tile's text (`object_popup_text` 0x4137C0, not read whole), a town's popup, a garrison's, the hero and town lists' rows, the minimap's, the panel's and the resource bar's help; a monster's and a hero's are built (`E24-design-m6.md` §6.58) | `MCL-STUB-146` | large, in steps | client; much is on the wire (v54, v144, v146) | M3's list; `E24-design.md` §4.14, §4.15; the hand test of `m7b` |
| A level-up's offer: the right press holds the skill's description | none | small | client | M4's list; `levels.rs`; `E24-design.md` §5.5 |

**L5 — What the engine must tell: texts and lists** (one `cross-lane` pull request, one protocol version)

| Item | Id | Size | Needs | Source |
|---|---|---|---|---|
| "Already visited" at a once-per-hero object; the Library's refusal of a low level | MCL-Q42 (a) | small | engine, wire | M4 |
| An ordinary week's and month's name drawn at random, the same for all players | MCL-Q40 (a) | small | engine, wire | M4 |
| The exact number of monsters that ask gold to join | MCL-Q63 (a) | small | engine, wire | M5 |
| A freed abandoned mine's real resource | MCL-Q48 (a) | small | engine, wire | M4 |
| The cursor's swords over a defended town or garrison; a visited bank's guards in its hint | MCL-Q37 (a), the rest | medium | engine, wire | M4 |
| A map author's biography of a hero | `MCL-STUB-102` | small | engine, wire | M6 |
| A record's random artifact drawn as what it became | `MCL-STUB-1` | small | engine, wire | M4 |
| *Done 2026-12-28 by the town lane, the client's half too (TWN-LST-001, protocol v169):* a town taken later stands last in the town list | `MCL-STUB-216`, lifted | – | – | M7; design-m7 §7.92 |

**L7 — A click or a key stops a walk**

| Item | Id | Size | Needs | Source |
|---|---|---|---|---|
| The walk one command, its steps streamed, the rest cancelled after the current step | MCL-Q87 (b), `MCL-STUB-24` | large | server and client; the engine's half is built (`AdventureCommand::Walk`, F5, ADR-0017 point 13) | M5's hand test |

**L8 to L10 — The adventure options, the quest log, the Kingdom Overview** (the notices of `MCL-STUB-7`; each a screen to read, record and build;
their facts are on the wire)

| Item | Id | Size | Needs | Source |
|---|---|---|---|---|
| **L8** The adventure options with the dig, and the puzzle map; the view of the world's puzzle button | `MCL-STUB-7`, `-121` | large | client (`GameQuery::Puzzle`) | `sub1/QUEUE.md`'s inbox, 2026-12-05 (E09 T74); `map.toml` 0x4051D0, 0x41AB00, 0x41A7F0 |
| **L9** The quest log, from the panel, the hero screen and the meeting | `MCL-STUB-7`, `-103` | large | client (the view's `quests`) | `map.toml`, `quest_log_open` 0x52E430 |
| **L9** An ally's quests from its garrison hero's screen | `MCL-STUB-220` (MCL-Q331 (b)) | small | engine, wire, the security doc | M7; `sub1/QUEUE.md`'s inbox, 2026-12-23 |
| **L10** The Kingdom Overview; its heroes page offers the specialists' Upgrade (`creature::specialty`) | `MCL-STUB-7` | large | client | `map.toml` 0x51E8D0, 0x51BD50, 0x51EE50; `E24-design-m6.md` §6.71 |
