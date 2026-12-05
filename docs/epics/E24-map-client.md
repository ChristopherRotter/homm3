# E24 — The adventure map client

Status: **refined** (2026-10-23, T0, with the user); **M1 closed** (2026-10-24, T6b: the
reviewers, the review list accepted by the user); **M2 refined** (2026-10-26, M2 T0, with the
user); **M2 closed** (2026-10-28, T6b2c: the user's hand test, the review list accepted at
T6b2a); **M3 refined** (2026-10-28, M3 T0, with the user); **M3 closed** (2026-10-31, T7c2: the
review list accepted at T7c1); **M4 refined** (2026-10-31, M4 T0, with the user); **M4 closed** (2026-11-23,
T6: six reviewers, their findings fixed or asked; the review list accepted at M5 T0); **M5
refined** (2026-11-24, M5 T0, with the user: the milestones split, M5 the hot seat on the
adventure map, M6 to M8 sketched); **M6 and M7 opened in parallel** (2026-12-04, the user: on
the sub-lanes `map-client-sub1` and `-sub2` beside the lane's M5, then M8; "The parallel plan"
below); **M6 refined** (2026-12-04, M6 T0, with the user); **M7 refined** (2026-12-04, M7 T0, with
the user); each lane's and sub-lane's next task in its `QUEUE.md`.
Lane: map-client (`docs/lanes/map-client/HANDOFF.md`: the autonomy contract, the user's asset
notes; its sub-lanes' `sub1/` and `sub2/`). Opened 2026-10-23 when the user split the client lane at E17 M3's closure (CLT-Q18).
Decisions so far live here (no ADR of its own yet; ADR-0020 and ADR-0024 bind it as they bind
E17). Working detail (code readings, formats, layouts): `docs/epics/E24-design.md`, created by
the first task that has detail to record; done tasks in full: [`E24-log.md`](E24-log.md).

## Goal

The adventure map drawn with the original's own assets, truthful to the original down to the
pixel and the frame as E17's battle is: stills of a map first, then the map moving in a window,
the adventure screen around it, the engine's whole games shown, and whole games played. On E17's
foundation (the decoders `h3-assets`, the compositor `h3-render`, the SDL adapter `h3-sdl`, the
string catalogue) and its capture harness, all common paths of the two client lanes. Battles
inside a game are the battle client's (E17); this epic hands them over.

## Decisions (the user, 2026-10-23, T0; E17's binding here too)

- **E17's decisions hold** (`docs/epics/E17-clients.md`, "Decisions"): exhaustive, automated
  diffs against the original's captures (the harness under Wine, never the installation); the
  original's drawing bugs fixed and reproduced only for the comparisons (`h3_render::Bugs`); its
  redraw artifacts not copied; graphics options per effect, `faithful` the default and the only
  setting the comparisons check; asset tables per expansion, committed, identifiers and numbers
  only; loading at checkpoints, as fast as the original; every text through the string
  catalogue; **every oddity of the original an open question** (`MCL-Q<n>`, the lane HANDOFF's
  autonomy contract).
- **M1 is the map view and the screen's frame** (T0): the panels right of and below the map
  (minimap, hero and town lists, status window, resource bar, buttons) wait for M3, when the
  pieces of `h3-view` they need sit in a common crate.
- **The map moving comes before the panels** (T0): M2 the animated map in a window, M3 the
  adventure screen.
- **Test maps through `h3_map::writer`, extended by this lane** (T0): what the situations need
  and the writer lacks (rivers, a tile's pictures and flags as given, any object template) this
  lane adds to the adventure lane's writer in **additive `cross-lane` pull requests** (the
  user's consent for that kind of change, 2026-10-23), each noted in the adventure lane's inbox;
  nothing the writer writes today changes.
- **The string catalogue stays common** (T0; `clients/text/`, as T9c made it): both client
  lanes add keys.
- **A text the original sets off its centre is centred** (the user, 2026-10-31, CLT-Q28 at E17
  M5 T8c, for both client lanes: `docs/epics/E17-clients.md`, "Decisions"): in the client's
  profile the text is centred, the original's place kept for the comparisons only
  (`h3_render::Bugs`, as the cursor's x); a reading or a recording that finds such a slip fixes it
  so, with no question needed (recorded here at M3 T7c1; none found in the map client yet).

## How the viewer sees a map (T0's finding; the types since T2: `h3_map_view::art`, `live`, *provisional*)

- **Two inputs.** The engine's import (`h3_map::import`) draws nothing and keeps no pictures: no
  terrain picture, no mirror flags, no template's DEF; it imports 5 of the 160 shipped maps
  whole, and its `ObjectView`s carry no index into the map's objects. The raw map
  (`h3_map::parse` → `RawMap`) keeps all of it: each tile's terrain, river and road with their
  pictures and flags, each template's DEF, masks and priority, each object's anchor. So the
  viewer takes the **static art** from the raw `.h3m` and the **live part** (which objects stand,
  what a random object became, the owners, the heroes, what the viewer has explored, the
  moment) from a second input. In M1 that input comes from the original's memory for the
  comparisons (`h3mem.py`, an additive harness change) or from the map's start where it needs
  no draw; the engine fills it from M4 on.
- **Random objects.** The original draws a shipped map's random objects (monsters, resources,
  artifacts, towns, dwellings) when the game starts, and the harness saw them differ from run to
  run (E17 design §6.3: the piles' amounts): a comparison on such a map reads what the original
  drew from its memory, never assumes the engine's draw (T4b: each object's template in memory,
  the copy a new game made for a random one, `E24-design.md` §2.7).
- **Where the reading starts** (`docs/exe/map.toml`): each map tile keeps a draw list of the
  objects over it; `place_object_tiles` (0x505B20) adds an entry per tile of an object's
  footprint through 0x505230, `object_tile_layers` (0x505060) gives each tile a draw layer from
  the template's masks (a flat template, the special grounds, keeps layer 0), and the objects'
  shadow pass is the encoding 3 drawer 0x47D930 (E17 design §3.3). The view (T1a's reading,
  `E24-design.md` §1): eleven passes over the whole view, tile (x, y) at (32 (x − vx),
  8 + 32 (y − vy)) clipped to (8, 8)–(600, 552), the view's top-left at adventure manager +0xE4.
  The objects (T1b's reading, `E24-design.md` §2): a 32 × 32 piece per tile of each object's
  draw list, the list ordered by its cells' layers; flat objects first, then every shadow, then
  the bodies by layer with heroes and boats as two-row objects (after layers 1 and 2), then the
  path's arrows.

## Milestones

Each milestone ends at a checkpoint with the user, after a fresh reviewer agent checked it. The
autonomy contract (lane HANDOFF) says what the agent decides alone in between. Tasks: the lane's
`QUEUE.md`, each about half a context; M6's and M7's in their sub-lanes' queues (`sub1/`,
`sub2/`), since the user ran them beside M5 and M8 ("The parallel plan", after M7).

### M1 — stills of the map view (closed 2026-10-24)

Tasks T0 to T6b and the exit record: `E24-archive.md` (verbatim); the build record: `E24-log.md`; the design: `E24-design.md` §1, §2. The set of 40 captured situations (`clients/map/situations/`) is exact; a change to the viewer runs `h3map.py drawn` first (the runbook).

### M2 — the map moving (closed 2026-10-28)

Scope, decisions, tasks T1a1 to T6b2c and the exit record: `E24-archive.md` (verbatim); the build
record: `E24-log.md`; the design: `E24-design.md` §3. Its decisions that bind later milestones
(in the archive): the walk's path always the engine's (M4, M5), never a client pathfinder; M3
T0's common crate for both lanes, the key table moved into it; the edge scroll's 16 pixels
(MCL-Q6). The 13 recorded sequences (`clients/map/sequences.toml`, `timelines/`) are exact; a
change to the viewer runs `h3map.py drawn` first (it checks every timeline too).

### M3 — the adventure screen (closed 2026-10-31)

Scope, decisions, tasks T0 to T7c2 and the exit record: `E24-archive.md` (verbatim); the build
record: `E24-log.md`; the design: `E24-design.md` §4. Its decisions that bind later milestones
(in the archive): `h3-ui` the one crate both viewers share (the key table by context, both
windows' own keys the map's); the panels' live part `h3_map_view::live`'s, from the original's
memory in a recording and from the engine from M4; only the clicks that change the view work,
every other button showing its press (its dialog or the engine's action: M4, M5); the cursor
over the map from given inputs (the tile's contents, the path's reach), never computed by the
client; MCL-Q22's, Q24's and Q28's fixes the client's, the original's behind `--bugs original`
(MCL-Q14, Q15 and Q21's follow-ups: M4's). The 50 situations and the 35 sequences are exact
on the whole screen; a change to the viewer runs `h3map.py drawn` first.

### M4 — the engine's games shown (closed 2026-11-23)

Scope, decisions, tasks T0 to T6 and the exit record: `E24-archive.md` (verbatim); the build
record: `E24-log.md`; the design: `E24-design.md` §5. Its decisions that bind later milestones
(in the archive): the input through `h3-protocol`'s whole-game record (ADR-0020 point 8), never
the engine read directly; one player's view; a fact the record lacks an `MCL-Q<n>` with a note
in the engine lanes' inboxes, never a rule copied into the client; the battles hosted in the
map's window through `h3-battle-client` (the binary's dependency), the host drawing the
switch's fades. The 56 situations and every sequence and scripted game are as recorded
(`drawn`); the golden replays' records play to their end headless, and in the window with
their battles. Its review list was accepted at M5 T0 (the archive's end).

### M5 — hot seat on the adventure map (refined 2026-11-24, M5 T0, with the user)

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
  recording of the original (the queue); then M5's closure, without a sixth kit (the user).
  A task that grows is cut at a seam agreed with the user.
- **Exit:** the hand-over, the clock's boxes and the battles' switches as recorded; a two-human
  hot-seat game on a shipped map played from the shell's Begin to a day limit, headless by
  script and in the window by hand, every command the engine's; no rules table or map text read
  in play; M5's review list accepted; a hand test on the user's machine.

### M6 — the hero's screens (refined 2026-12-04, M6 T0, with the user; the sub-lane `map-client-sub1`)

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
  army dialog and Leave Guards); T2 the
  recruit dialog; T3 the hero screen (its facts first); T4 the meeting and a garrison's exchange; T5
  the spell book and the casts on the map; T6 the other visit windows; T7 a whole game; T8 M6's
  closure (the reviewers, the review list, the kit `m6a`, a hand test). Done tasks in full:
  [`E24-log-m6.md`](E24-log-m6.md); the design: [`E24-design-m6.md`](E24-design-m6.md) (§6).
- **Exit:** each window as recorded; a hot-seat game that opens each one through play, every
  command the engine's; no client table for a fact these screens show; M6's review list
  accepted; a hand test on the user's machine.

### M7 — the town screen (refined 2026-12-04, M7 T0, with the user; the sub-lane `map-client-sub2`)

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
  notes for them (this sub-lane's queue). **Not in M7:** the Castle Gate and the Grail's building
  (E09's increment 8: their click keeps a notice until the engine builds them), the Kingdom
  Overview (unplaced, M6 T0), a siege (the battle client's), live play (M8).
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
  the left presses; T2c3 a selection, Split, the switches and Space);
  T3 the town screen in play (its three entries with `Open`, the town list, Exit, the music, the
  bars' heroes); T4 the hall and its builds; T5 the fort and the Mage Guild; T6 the town-only
  windows, the Thieves' Guild, the town events' boxes and M6's dialogs hosted; T7 a whole game;
  T8 M7's closure (the reviewers, the review list, the kit `m7a`, a hand test). Done tasks in
  full: [`E24-log-m7.md`](E24-log-m7.md); the design: [`E24-design-m7.md`](E24-design-m7.md) (§7).
- **Exit:** the town screen and each window as recorded; a hot-seat game that builds, recruits
  and opens each window through play, every command the engine's; no client table for a fact
  these screens show; M7's review list accepted; a hand test on the user's machine.

### The parallel plan (the user, 2026-12-04)

M5's rest and M6 to M8 split along the seam between the hero's screens, the town screen and the
transport, on three agents at once (`docs/08-work-process.md`, "Sub-lanes"); the lane HANDOFF
holds the id ranges. The user's plan; the points after the first the agent's, *provisional*, each
confirmed at the milestones' T0s.

- **Who:** the lane M5 (a fourth hand test, the closure), then M8; `map-client-sub1`
  M6; `map-client-sub2` M7. Each milestone begins with its T0 with the user, as M5 did.
- **The dialogs both screens show have one owner, M6's** (confirmed by the user at M6 T0). The original shows the same dialog
  from a map's object and from a town: the recruit dialog (a dwelling's hire, the town's
  recruitment), the market (a Trading Post, the Marketplace), the Shipyard, the Tavern (a map
  Tavern's, the town's), the creature dialog (its Upgrade in a town: the town lane's E09 T70
  note) and the army's exchange and split (the meeting's, the town's garrison and visitor bars),
  the spell book, the hero screen opened from a town. M6 builds them; M7 builds the town's own
  parts first (the town's view, the hall and its builds, the fort, the Mage Guild, the windows of
  the buildings only a town has) and hosts M6's once merged. A shared dialog M7 needs before M6
  has it is asked of the user, never built twice.
- **Where the agents meet:** each screen in modules of its own, joined to play at one place (the
  notices of `MCL-STUB-7` narrowed per screen); `h3_map_view::timeline`, `notice` and
  `h3_map_client`'s `play`, `hot_seat`, `window` and `paint` are what all three change: merge
  `master` before each push.
- **The session underneath:** M6's and M7's screens send their commands and take their facts
  through play's session (`h3_map_client::hot_seat`), never around it; M8's first build task puts
  the seam for the server under that session with no behaviour changed.
- **The user's checks:** a kit and its notes named by milestone (`m6a`, `m7a`, …) in the user's
  `clients/out/win/`, so that hand tests of different milestones do not mix; the README's E24 row
  updated by whichever agent closes a milestone, in its `shared/` pull request.

### Later (refined when they come)

- **M8, live play against the server** (the lane's, after M5; its first build task the session's
  seam, the parallel plan).
- **The pictures from the server** (M5 T0's decision): an ADR amending ADR-0020 point 8, then the
  cross-lane work (the import keeping the map's pictures, the wire revealing them as discovered);
  placed with the user after M5.
- **A computer's turn as the original shows it** (M4's review item 6, accepted at M5 T0):
  `ai_hero_turn` and its callers read once E31 gives the computers turns.
- A spectator's view of a game (M4 T0); a loaded saved game's draw lists, if a comparison needs
  one (M1 T6b); shipped maps with towns once E09 builds them.
- HD layouts, graphics options beyond `faithful`, video.

## Research items from the asset notes

| Item | Where |
|---|---|
| 9. The adventure map's object draw order (the user: neither they nor VCMI got it exactly right); the objects' shadows | **Closed** (T4b): M1 T1b (read, `E24-design.md` §2), T4a (its frames, §2.6), T4b (random objects, shipped maps' views, §2.7); heroes and boats among the layers since T5a (§2.8) |
| 3. Licences of MMArchive and homm3-unpacker before reading their code | stop the line: a question first, when a task wants them |
| 4. The video archives | later |
| 7. The HD patch as a source of fixes and for HD | later |

## Risks and known gaps

- **The original's moment.** A still is exact only at a known game time: whether the harness's
  virtual clock (`xdd.dll`) drives the adventure map's animations and colour cycles as it drives
  the battle's (T3b2: it does); the palette step is read from memory, the menus run in real time.
- **Random objects drawn in real time** (above): the comparisons depend on reading them from the
  original's memory.
- **The engine lags the viewer:** a record lacks facts the original shows (M4's MCL-Q36 to Q55:
  a hero coming into sight, a mine's production, a Box's untold rewards, the days without a
  town), each built plainly meanwhile and asked of the engine lanes; the towns' screens (E09) and
  the end of a game (E10) come with their epics.
- **The engine's games against the original** (M4): only what no random draw separates compares
  frame by frame (scripted commands on maps without random objects between them); a computer
  player's moves cannot be scripted in the original, so its turn is compared by what the viewer
  sees of it, not by its choices.
- **M5 rests on other lanes:** the shell's own crate (the client lane), a loaded game's humans
  (the adventure lane), the facts the view lacks (the adventure and server lanes); T2 builds
  `h3-map-client` first so the shell's move has a target, and each gap is built plainly
  meanwhile.
- **The writer belongs to another lane:** each addition is a `cross-lane` pull request; a
  situation waits for its merge.
- **Wine is not Windows** (E17's risk): a difference only Wine could cause needs a check on
  Windows.
- **The map's input without the engine** (M2): a direction key steps the hero through obstacles
  (the original's `hero_step_allowed` is the engine's rules, M5), a click shows only a path a
  recording or a situation gave (the engine's paths: M4, M5), and no step costs points (the
  walk on after a held key's release has no end but the queue's: MCL-Q10). In play since M5 T4a
  the engine's: its reach, its walks, its refusals.
- **The facts the view lacks in play** (T4's list, begun at T4a, completed at T4c by the facts
  audit: design §5.29): every fact play shows comes from the record, the decision or `observe`
  (MCL-Q60, `SRV-STUB-5`) but these, each asked of the engine lanes (their inboxes told): a
  hero's name and portrait (MCL-Q61), the map's texts (MCL-Q62; Pandora's Box's still read from
  the map file meanwhile), a monster's exact count (MCL-Q63), the teams (MCL-Q64), the derived
  values (MCL-Q65, with MCL-Q36: the artifacts' skills, Leadership, Luck), a level-up offer's
  level (MCL-Q66), an unnamed town's name (MCL-Q67, the client's seeded pick meanwhile), a
  join's slot (MCL-Q69); the selected hero's costs past today and the tiles a monster guards
  (MCL-Q37), a step's own points and reveal (MCL-Q39); a once-per-hero mark (`SRV-STUB-4`),
  where an added artifact lands (`SRV-STUB-7`), a mine's income (`SRV-STUB-10`). Taken from the
  record at T4c: the Warrior's Tomb's morale, a Cartographer's price and tiles, the
  observatories' visit, the Deity's week, a reply's object taken, the slots where told, a
  creature's number (the packs' handle, `engine::Creatures`). An unasked decision (a hire, a
  Shipyard, a visit window, a meeting, an army dialog) is closed by its notice (`MCL-STUB-7`)
  until M6 and M7 build it (a monster's offer played since T6a, the guards' questions asked since
  T6e1).

## Review lists

M1's review lists (three reviewers, T6b; the list accepted), M2's (accepted at T6b2a), M3's
(six reviewers at T7, the list accepted at T7c1) and M4's (six reviewers at T6, the list
accepted at M5 T0 with the user's six answers): `E24-archive.md`. Later milestones add theirs
here.

**M5's** (queued for its closure, T8):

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

**M7's** (queued for its closure, T8):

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
  eleven hover keys (`map.town.special`'s 45 forms by `<faction>-<building>`); the resource bar's
  areas in the adventure layout; `h3-map-view town-frames` and `drawn`'s comparison of every
  frame ours writes with the recorded screen in effect; the cursor hidden through the fade.
