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
the user); **M5 closed** (2026-12-05, T8: five hand tests on the user's machine, the review
list accepted); each lane's and sub-lane's next task in its `QUEUE.md`.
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
- **No freeze for loading content** (the user, 2026-12-05, at M5's closure): the window's loop
  never stops to load or decode content (a battle, its sounds, a screen) while the screen should
  move or answer; such work is done ahead of time or off the loop, and measured (the window's
  report: the frames after their time). M5 T12b's battle load at the walk's reply was one: on a
  thread of its own since M5's follow-up (design §5.56); the client lane told (its inbox).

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

### M5 — hot seat on the adventure map (closed 2026-12-05)

Scope, decisions, tasks T0 to T13 and the exit record: `E24-archive.md` (verbatim); the build
record: `E24-log.md`; the design: `E24-design.md` §5.22 to §5.54. Its decisions that bind later
milestones (in the archive): **the engine and the server the only authority** for a client (facts
first: no rules table of the client's and no map text read in play, a fact the view lacks an
`MCL-Q<n>` with a note in the engine lanes' inboxes; the map file the pictures' source until an
ADR moves them to the server); **the shell on top** (`h3-map-client` the map's adapters, the
shell's crate calling its play, which hosts the battles through `h3-battle-client`); a computer
colour's turn ended at once until E31 (`MCL-STUB-5`); the original's random picks drawn in play
from the client's own seeded generator. A two-human hot seat on Judgement Day plays from the
shell's Begin to day 8, headless by script and in the window by hand, every command the engine's;
the hand-over, the clock's boxes and the battles' switches as recorded; five hand tests on the
user's machine (kits `m5` to `m5e`), the last two findings reproduced in the sandbox before their
fix (T13). Its review list was accepted at the closure with the user's conditions (the archive's
end); its follow-ups in the lane queue: the visit's end as `visit_and_update` draws it (done
2026-12-05, design §5.55), the battle loaded without a freeze (done 2026-12-05, design §5.56),
MCL-Q97's recording (done 2026-12-05: nothing replayed, design §5.50), MCL-Q97 (b) (the user's
change: another human's moves played after the viewer's cover; done 2026-12-05, design §5.50,
the log's "MCL-Q97 (b)").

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
  game's meeting, `MCL-STUB-126`; design §6.57 to §6.61); **left:** the stubs a second pull request of T9
  builds (the review list, below), M6's archive. Done tasks in full:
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
  notes for them (this sub-lane's queue). **Not in M7:** the Castle Gate (E09's increment 8: its
  click keeps a notice until the engine builds it; the Grail's building joined T6a once E09 T83
  built it, the user, 2026-12-09), the Kingdom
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
  §7.86, protocol v158); left: the user's hand test of the last kit `m7c` (M7 closes when it
  passes). Done tasks in
  full: [`E24-log-m7.md`](E24-log-m7.md); the design: [`E24-design-m7.md`](E24-design-m7.md) (§7).
- **Exit:** the town screen and each window as recorded; a hot-seat game that builds, recruits
  and opens each window through play, every command the engine's; no client table for a fact
  these screens show; M7's review list accepted; a hand test on the user's machine.

### M8 — live play against the server (refined 2026-12-05, M8 T0, with the user)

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
  - **T9 in progress**, the closure: seven reviewers and their findings' fixes **done** 2026-12-22
    (§8.51; R4-4 with M6's closure, T8 there, 2026-12-22); the hand test of the kit `m8a` **played to its end**
    2026-12-22, its findings fixed (§8.52 to §8.55). **Left:** the user's second look, the kit `m8-net`, his answers,
    M8's archive.
  - **T10 done** 2026-12-23, the known differences made the original's (19 items; §8.55 to §8.60; protocol v163).

### The last task — the client's gaps no milestone holds (the user, 2026-12-22)

**Who:** the first lane at work on E24 (the lane with M8, `map-client-sub1` with M6, `map-client-sub2` with M7)
that has finished its own milestone takes it, says so in its HANDOFF, and cuts it with the user at its start;
the others may then take parts by agreement. E24 closes after it. The rule for all of it: built like the
original ("Faithful to the original", `docs/08-work-process.md`).

- **The right mouse button on the adventure screen** shows nothing on any turn (`Action::RightPress` is empty;
  accepted with M3's list, no task since; the largest gap). In the original it holds a popup over: heroes, towns
  and monsters (their quick views; a monster's number only under Visions, the user's rule of 2026-12-22: else the
  size word and the plural), every object's text, the hero and town lists' rows, the minimap, the panel's buttons,
  the resource bar (`E24-design.md` §4.14, §4.15; much is on the wire since v54, v144, v146). In steps, each
  recorded. M6's T9 may bring the monsters' popup and the hero's quick view under Visions first.
- **A level-up's offer:** the right press holds the skill's description (`levels.rs`; `E24-design.md` §5.5).
- **A music track begins at once;** ours is silent until it is decoded, about 180 ms at a hand-over (`audio.rs`).
- **Sound ledger:** the adventure rows still `missing` (0x4AAB70, 0x4C6FB6, 0x599650).
- **Screens and data stubbed with no task:** `MCL-STUB-7` (the kingdom overview, the quest log, the adventure
  options with dig, the puzzle map), `-102` (the map author's biographies), `-103`, `-121` (the Quest Log's and the
  puzzle map's buttons), `-108` (the spell book's page shared with the battle's); and what of the three milestones'
  stubs is still open when it starts.
- **The open questions answered "as the original's"** (the user, 2026-12-22, 20:46; each decision in
  `docs/lanes/map-client/QUESTIONS-ANSWERED.md`; M7's two in its T9, M8's in its T10). The engine's and the
  server's parts are told in their inboxes; the sizes are estimates.
  - *Walking and paths*
    - **A click or a key stops a walk** after the current step (MCL-Q87 (b); lifts `MCL-STUB-24`). Large: needs the
      server to stream `Walk` (the engine's half is built, F5).
    - **Each step lifts its fog and takes its points** (MCL-Q39 (a)). Medium, with Q87: the points are told since
      F5, the reveal per step needs the server.
    - **The Swan Pond's bar empties once its box closed** (MCL-Q92 (a)). Small, with Q39.
    - **A path past today's reach**, later days in red, kept for the next days and through a save (MCL-Q88 (a)).
      Medium, the client's alone: the engine answers `GameQuery::Route` (F4); the save's place is the client lane's.
    - **The cursor's days to a far tile, its swords over a defended town or garrison, a visited bank's guards in its
      hint** (MCL-Q37 (a)). Medium: the days from `Route`, the other two need the engine.
  - *The fog and other players' moves*
    - **An enemy hero steps out of the fog and back into it** (MCL-Q44 (a)). Medium, needs the engine; amends
      ADR-0016 point 6 (its text in a `shared/` pull request).
    - **The hourglass of a computer's turn** fills by its heroes' movement (MCL-Q43 (a)). Small, needs the engine and
      the server, which send the glass's level alone, no numbers.
    - **The view goes to each of a computer's heroes in sight**, one that stands still too (MCL-Q45 (a)). Medium,
      needs the engine.
    - **A computer's hero taking something beside him** is shown: view, turn, fading, sound (MCL-Q46 (a)). Medium,
      needs the engine.
  - *Texts from the engine* (each small, needs the engine)
    - **"Already visited"** at a once-per-hero object, and the Library's refusal of a low level (MCL-Q42 (a)).
    - **An ordinary week's and month's name** drawn at random, the same for all players (MCL-Q40 (a)).
    - **The exact number of monsters that ask gold to join** (MCL-Q63 (a)).
    - **A freed abandoned mine's real resource** (MCL-Q48 (a)).
  - *Sounds and small ones*
    - **Each battle draws one of 8 opening sounds and one of 4 tracks** (MCL-Q96 (a)). Small.
    - **A map battle's obstacles are the tile's own** (MCL-Q49 (a)), the obstacles only, never the dice. Medium, the
      battle lane's: the original's generator (`docs/formats/installation.md` §7.66, "Draw-exactness").
    - **Enter on the map moves the view** (MCL-Q108 (a)). Small, after a reading.
    - **A hero's walking pose** at a hot seat's turn start and after unseen moves (MCL-Q82). Small, after a reading
      (0x4CCAB4).
    - **Auto Combat enabled when a computer attacks**, in the recorded test games (MCL-Q83 (a)). Small, in the server:
      `h3-server record` keeps a scripted player a computer.
    - **A chest's box with both amounts in a replayed record** (MCL-Q41 (a)). Small, the client's alone.
- *Not built, slips of the original (the user, 2026-12-22):* the empty box of a map's timed event with neither text
  nor resources.
- *Nothing to build:* the map's track after a battle goes on at its kept place in the original as in ours (MCL-Q78,
  settled 2026-12-22 by the game's own sound library; `MCL-STUB-11` lifted).
- **Still to be recorded or read, by an agent under Wine, not by the user:** Town Portal to an ally's town and
  Dimension Door from a boat (M6 T9's rest); a battle against another player's hero that ends in a draw
  (`MCL-STUB-12`); whether `map_timed_events` 0x4CD910 holds a negative amount at 0 (MCL-Q86, a reading).

### The parallel plan (the user, 2026-12-04)

M5's rest and M6 to M8 split along the seam between the hero's screens, the town screen and the
transport, on three agents at once (`docs/08-work-process.md`, "Sub-lanes"); the lane HANDOFF
holds the id ranges. The user's plan; the points after the first the agent's, *provisional*, each
confirmed at the milestones' T0s.

- **Who:** the lane M5 (closed 2026-12-05), then M8; `map-client-sub1`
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
accepted at M5 T0 with the user's six answers) and M5's (accepted at its closure, T8, with its
additions T9 to T12): `E24-archive.md`. Later milestones add theirs here.

**M6's** (compiled 2026-12-22 at its closure, T8, from the design notes §6.1 to §6.56 and the fixers'
reports; read with the user the same day, who accepted an entry only where it is the original's; brought to
that at T9, §6.57 to §6.61). "Not recorded": no capture of the original shows the case, ours follows the
reading of its code. **29 entries, no open question, 21 stubs:**

- **The original's now, nothing left:** 2 to 6, 8, 10 to 13, 22, 23, 26, 27.
- **Other than the original's by the user's word:** 1 and 9 (an artifact on the pointer stays where it was
  picked up); in 3 a key let go under a held box, in 15 Scuttle Boat's pointer, in 18 an ally's own order.
- **What is left held by a stub** (named in the entry): 14, 15, 16, 17, 18, 19, 20, 21, 25.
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
   tested over a server, never played there by hand (§6.22, §6.30, §6.35, §6.36).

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
    T9 (§6.58). The battle's book turns them without it still (the client lane's inbox).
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
    by the user's word, MCL-Q290). After a jump that leaves
    hardly any movement, whether the hero "may still move" is what the path search reaches, not the
    original's cheapest step: it needs the engine and the wire (`MCL-STUB-145`, §6.58).

**Meeting**

16. **The Scholar's box** before the meeting (who taught and learned which spells, at most eight
    pictures): recorded at T9 and made exact (each list its highest level first; a spell above 57
    named and pictured one off, in every window; §6.59). With an ally's hero what he learned is left out
    (`MCL-STUB-136`).
17. *(made the original's at T9, §6.57: a worn artifact swapped onto the other hero's combination that does
    not fit back on the giver; both backpacks full: MCL-STUB-142)*
18. *(settled by the user, 2026-12-22: an ally's backpack turned at the meeting stays the ally's own order;
    his creatures' morale the original's since T9, §6.57, one description MCL-STUB-144)*
19. **In a network game** the meeting is open on both players' machines, as the original's: the arrow of
    who acts, the button that hands the action over, both giving their own hero's things (T9, §6.61). Left:
    the exchange screen's chat (`MCL-STUB-153`), and an artifact on the acting player's pointer still
    shows at its place to the other (`MCL-STUB-149`).

**Altar, Hill Fort, view of the world, combinations**

20. **The view of the world** opens by V too, the plain view (made identical at T9, §6.58); the adventure
    options' button for it waits for that dialog (`MCL-STUB-7`; §6.46, §6.47). Its minimap's unexplored
    mines and towns (`MCL-STUB-120`) and its puzzle map's button (`MCL-STUB-121`) are not the original's yet.
21. **The question to assemble a combination after a gain** (a purchase, a pickup, a reward), answered
    yes in a market or before a level-up, is carried out once that window closes; nothing on the
    screen shows the difference. A new game's bonus artifact asks before the map, over the loading screen,
    which comes back from its fade for it; a network game's host is not asked (`MCL-STUB-148`), and a beaten
    hero's artifacts ask nothing (`MCL-STUB-125`; §6.48).

**Tavern, markets**

22. **A hire at a map's Tavern** shows on the map as the dialog closes: the new hero on the Tavern's
    entrance facing right, the lists, the gold; the visiting hero stays selected: the original's,
    recorded at T9 (`tavern-hire`, §6.59).
23. *(made the original's at T9, §6.57: the rumour's leader by his own name; the offered hero's numbers were;
    a dismissed hero's visit bonuses end with its service: MCL-Q285 (a), `ADV-QUIRK-94`)*
24. **The Tavern's film** comes from the installation's `Data\Video.vid`; without it its place stays
    empty, told in play's report alone. Back from the Thieves' Guild or a held
    hero it goes on where it stood: the original's, recorded (§6.35, §6.36, §6.59).
25. **Markets:** *(a player sent resources is told by whom, as in the original, since T9: §6.60; over an open
    window late, `MCL-STUB-151`; a computer's requests not at all, `MCL-STUB-152`)*. With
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

None blocks anything; (a) is what is built and recommended.

- *(MCL-Q201, Q202, Q205, Q208 to Q211: answered by the user, 2026-12-22, `QUESTIONS-ANSWERED.md`; what
  they change built at T9, §6.57)*
- *(MCL-Q214, a team-mate's hero met in a hot seat: gifts alone; MCL-Q285, a dismissed hero's visits' bonus
  ends with its service, `ADV-QUIRK-94`; MCL-Q286, a swapped artifact stays where the dropped one came from;
  MCL-Q291, the owner sees its own hero's disguise: each answered (a) by the user, 2026-12-22)*
- **MCL-Q287**, a boat built at an own Shipyard clicked from afar: the original's resource bar keeps the old
  numbers until something else draws it; play shows the price at once (b), recommended as a drawing slip.
- *(MCL-Q289, a cast holds the map until its spell's sound is over: (a), the original's wait, settled by the game's
  own sound library, 2026-12-22)*

**Open stubs of M6 (`docs/stubs.toml`)**

- **MCL-STUB-7:** the kingdom overview, the quest log and the adventure options (dig, puzzle map, plain
  view of the world) show a notice; no milestone has them yet.
- **MCL-STUB-102:** a hero's biography written by the map's author is not shown (his type's, or his
  name); the engine's view lacks it.
- **MCL-STUB-103:** the Quest Log button does nothing on the hero screen and at the meeting.
- **MCL-STUB-108:** the map's spell book does not remember the page the battle's was left on.
- **MCL-STUB-115:** the spell book opened at the Altar still lists the spells of an artifact that lies on the
  altar (a Tome's); the engine is to answer for the hero without it. The book itself is built (§6.64).
- **MCL-STUB-120:** the view of the world's minimap marks an unexplored mine or town by its entrance
  tile, not its whole shape; a change of the wire.
- **MCL-STUB-121:** the view of the world's puzzle map button shows a notice.
- **MCL-STUB-125:** a beaten hero's artifacts that complete a combination ask nothing after the battle;
  the hero screen's right press assembles them.
- **MCL-STUB-134:** a map's own rumour is an empty frame for a player who joined by the server without
  the map's file; the server is to send the text.
- **MCL-STUB-136:** the Scholar's box with an ally's hero tells only what your own hero learned, none
  where only the ally's did; the engine tells an ally's lessons to him alone.
- **MCL-STUB-142, -144** (T9, §6.57): item 17's swap with both backpacks full; the alignments named for an
  ally's army whose every stack's morale is at a bound.
- **MCL-STUB-145:** after Town Portal or Dimension Door "may the hero still move" is whether a tile can be
  reached, not the original's cheapest step; the engine and the wire are to tell it.
- **MCL-STUB-146:** a right press on the map shows a monster's and a hero's popup alone: no other tile's text,
  no town's or garrison's, none over the lists and the panels.
- **MCL-STUB-147:** the owner's quick view of its hero under Expert Disguise shows the true army; the wire is
  to tell a player its own faction.
- **MCL-STUB-148:** the combination's question for a network game's host whose new game's bonus artifact
  completes one: the wire is to tell which artifact the bonus was.
- **MCL-STUB-149:** in a network game's meeting the artifact on the acting player's pointer shows at its place
  to the other.
- **MCL-STUB-151:** a box another player's message brings (resources sent, a player out of the game) waits
  for the window that is open to close; the original shows it over the window at once.
- **MCL-STUB-152:** a computer ally's requests for resources are not told; the engine makes none yet.
- **MCL-STUB-153:** the exchange screen has no chat (Tab's line, the lines between the armies).

The town's market screens (the Conflux's button to the Artifact Merchants, a town's Freelancer's Guild)
are M7's T6e3's to host, and on M7's list. No `missing` row of M6's in `docs/exe/sounds.toml`.

**M7's** (queued for its closure, T8). Read with the user 2026-12-16 (design §7.63): **accepted**
the items of T1a1, T2b, T2c1, T2c2a, T2c2b, T2c3, T3a1, T4c1, T4c2, the T90 read-in, T3b1, T5d1
(no book for an ally's visitor), T6a4 (the Transformer's work at Cancel), T8's R2-2, closure fixes,
R3-5, R3-1 and R3-3; **fixed by T8b** (the original's now): T6b3/T6b4's Den window (no fade is the
original's; Exit's press sample), T5d2's refused hire, T6c3a's event Shipyard, T6c3b's start
selection, T3b2b's facing and sleep; **still provisional**: T6d3/T6d4's and the T92d read-in's
Upgrade offer (R6: asked of the engine since 2026-12-22), T3a2's visit boxes (R8 (a), built
2026-12-22; MCL-Q325), T6c4, T6c3b's
building visit, T6a3, T7c1, and T8b's own below.

- The press sample and the town's samples (M7 T8b, *provisional*; design §7.63): every map
  model's buttons through `h3_ui::press` at the effects' volume (the original's 64 not carried by
  `Cue::Effect`); no sample at a town screen's held button's re-entry (no held state in the
  model); the build's show not waiting for `buildtwn`'s end (the recordings silent); the
  Transformer's sample not cut at its close; the walk's terrain track asked before its last
  tile's visit (the original's after).
- Play's wake by a dialog's deadline (M7 T8b, *provisional*; design §7.63): `Dialog::due()` (the
  town's `Screen::next_due()`, the recruit dialog's cards), the close's fade out on the host's
  time; the window games exact with more frames shown.
- A turn's first selection (M7 T8b, *provisional* for its open case; design §7.63): a new game
  with no hero selects town 0 (the original's byte stays 0, not recorded).
- The town's Tavern and the University on another player's turn (M7 T6e2, *provisional*;
  design §7.71, §7.72): the hired hero's visit after the lower bar's dissolve modelled from the
  build's visit, not recorded; the read-only University's four schools the town part's, a school
  the scenario bans not left out; the cursor hidden over a tavern offer's held hero screen (the
  recording's) now in M6's map Tavern in play too; Recruit for a player not human disabled, not
  hidden, its hint an empty line (MCL-Q313 (c)) in `h3_ui::tavern` (the client foundation).

- The market's windows over the town screen (M7 T6e3, *provisional*; design §7.73 to §7.77): an
  ally's hero visiting an own town gets the refusal's box; with `visitor_only_trades` off the
  merchants' and the guild's clicks still show the original's box to a garrison hero; the cursor
  hidden under a held box and no hover after a screen's button until the mouse moves, on the map's
  markets too (as recorded).
- The Castle Gate (M7 T6e4, *provisional*; design §7.78 to §7.81): an ally's visitor gets the
  no-visitor box; Split's mode ends at every change of town (MCL-Q321); the sent hero's old path
  dropped (`MCL-STUB-212`).
- The review's fixes (M7's leftovers, *provisional*; design §7.84): only the viewer's own hero is the
  University's student, with none the description's box; a hired hero's visit ends with the
  refresh and no hover (not recorded).
- The Upgrade's offers told with the town screen's facts, no query of their own (M7 R6,
  *provisional*; design §7.85): an answer older than the stack shown is passed over.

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
  Statue's and the Legion's shares none until T3 takes the engine's `GrowthInputs`); the keys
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
- The bars' selection, Space and the switches (M7 T2c3, *provisional*; design §7.19): the
  garrison logic's texts and modes moved from M6's army dialog into `h3_map_view::garrison`
  (`Hints::army` and `Hints::town`, `Mode`, `Named`, `slot_of`; the town's last stack E09 T21's,
  every bar the screen player's: the owner tests not built); `town::sequence`'s `Town` and
  `Opening::after` (each change's facts given ahead: the original's kept live parts now, the
  engine's view at T3), the select and Split's mode (the moves refused until T3), Space by the
  facts after it, the switches (the new town's pieces at the input, the list's slots drawn again
  with the old place and arrows, the old screen faded out, the load at +150 with its hover's
  text, the end at +250, inputs during it refused), `Screen::over`; every message running the due
  frame step first (0x5D33B1), the closing's step unseen; the `music` lines (the town tables'
  `music`); `split` and `music` compared; the harness's live parts after each change
  (`<id>-live-<n>.toml`).
- The town screen in play (M7 T3a1, *provisional*; design §7.20): `town::shown::TownShown` (the
  facts the drawing and the model read, a still's or the view's), `town::played` (the list in the
  view's order, the heroes' portraits their types', MCL-Q303's inputs none), `h3-map-view`'s new
  dependency `h3-towns` (the engine's derivations); `town_screen::Kit` shared with
  `town-frames`; `town_play` hosted as a `dialogs::Dialog` (`busy`, `music` new; the left press
  taken at the release as a click but on the arrows, the slots and the resource bar; a press over
  an OK box its OK; no right button in play; the inputs during the loads dropped; the map's track
  asked again after the close); the timeline's `town_asked` and `close_town`
  (`Closing::select`); `Notice::TownWindow`'s text (the client's words); no `Open` at a switch
  (MCL-Q304 (a)).
- The town screen's heroes' moves in play (M7 T3b2b, *provisional*; design §7.24): the close's
  `TownAfter` from the engine's views at the opening and the close (`engine::town_after`), given
  at every town screen's close; a come hero drawn as a reveal's but facing as this view last drew
  it (the view names no facing, MCL-Q58); a standing hero's sleep kept by the loop (the engine has
  none; whether a move writes the hero's +0x11C not read); play's ids noting a come hero as the
  newest map hero on its tile; a refused heroes' move's box in play by the error's name.
- The hall and a building's dialog (M7 T4c1, *provisional*; design §7.27): the town table's
  `[faction.hall]` (slots, the faction's chain steps, `guild_top`, `name_dx`), the layout's
  `[hall]`, `[kingdom_bar]` and `[build]` (the cost's places by count; the cost items' ids 100 and
  110 on, the client's: the original's share 65535); `hall::Facts` by original id; the stills'
  facts the engine's but the treasury and the day's mark (the kept part's; the water the engine's
  view's since T4d1, §7.29).
- The hall over the town screen and the build's show (M7 T4c2, *provisional*; design §7.28): the
  opening's `HallKit` and the host's `HallFacts` (`Ask::Hall`, `Ask::Build`), the show's `Display`
  (the dissolve's eighths over the screen at its start), a flashed outline's name
  (`<outline>@<entry>.pcx`); the town's hover at the hall's end only where the mouse moved; the
  replay's facts after a build play's with the panel's picture and list kept.
- The fort's window and the guild in play (M7 T5d1, *provisional*; design §7.35): no spell book's
  offer in an ally's town (the engine sells an ally's visitor nothing, TD-11; the original offers
  it), the guild's spells the engine's draw, the fort's rows' groups from the viewer's own
  generator seeded by the time, the question's Yes and No by their buttons (the model takes their
  keys), a refused purchase told with the guild opened all the same.
- The hires in play (M7 T5d2, *provisional*; design §7.36): M6's recruit dialog split from its
  session (`recruit_play::Recruit`, the map's `Hosted` around it) and hosted by the town screen,
  its cards stepped at the screen's shared deadline from the viewer's own generator seeded by the
  time; a town's dialog closed after a purchase by the engine (MCL-Q308, the T90 read-in §7.56:
  the client's `Close` dropped); a horde's `Recruit` tried before its level's dwelling (the replay's order); a
  refused `Recruit` or a dialog that does not lay out told in the report only (the window closed
  at once, no box); the right button taken over the fort's window and the guild alone (the town
  screen's held boxes still not in play); `h3play.py`'s `rclick`.
- The town-only windows in play (M7 T6a4, *provisional*; design §7.40): the Blacksmith's Buy
  tested on the view (as the book's offer), its facts after a purchase at its box's close; the
  Skeleton Transformer's work sent at Cancel (the original converts at Convert) as the engine's
  commands in the agent's order (each given slot transformed in place, then the stacks gathered
  and placed, a `Split` exchanging two stacks of one creature).
- The Thieves' Guild (M7 T6b3 and T6b4, *provisional*; design §7.43, §7.44): the layout's
  `[thieves]` format, the window's facts' shape and the client's ids for the fill's id −1 items
  (`town::thieves`); in play the Den's window asked at its box's close and hosted over the map
  (`thieves_play`) with no fade and no button sample, a fact the view lacks closing it (told in the
  report); the Tavern's way left to M6's tavern dialog (`Hosted::open` takes the session's guild).
- M6's dialogs over the town screen (M7 T6d3 and T6d4, *provisional*; design §7.52 to §7.55): the
  replay's engine game begun with the kept facts (the bars' armies, the hero screens' experience,
  the level-ups' offers: the replay host alone); a held window's close keeping the selection; the
  town's luck under the Hourglass; the Upgrade's offer settled in the client over the view's
  ever-built set (no engine query); a disabled Upgrade's remnant to the next frame step, and in
  play a disabled Dismiss's on another player's turn alike (not recorded there); a hero's next
  level after an answer shown in the same window, a level given at once laid out from the view
  after the command; `close_levels`' default kept only for a level-up the screen could not lay
  out and for a screen that did not open (a build's visit hosted since T7c2, §7.60).
- The town screen's facts asked (the inbox's E09 T90 read-in, *provisional*; design §7.56): a
  server's late answer kept apart and the shown town renewed when it came changed (`Screen::renew`,
  not during a switch or under a purchase's box); the ship after a Shipyard's build from the answer
  asked after it (`town_build_effects` not read); the replay's engine game playing Red's `Switch`
  at its switches.
- A hero's visit at the opening (M7 T3a2, *provisional*; design §7.21): a hero's own boxes alone
  (`town::visit::boxes`: the engine's events go to the hero's owner, the view's), so another
  player's hero shows none; the original's test (its "human here") not weighed against an ally's
  visitor.
- The bars' windows' close (M7 T3b1, *provisional*; design §7.22): the split dialog's close the
  hover at no item, the status bar emptied (`Screen::window_closed`; recorded in
  `castle-split-bars`, the message the dialog's last not read).
- A building's visit at a town event's build (M7 T6c3b, *provisional*; design §7.48):
  `town::visit::of_building`'s boxes with the hero's marks and spell points the caller's to weigh
  (none weighed) and the Academy's experience its record's (the hero's Learning not applied); the
  colour's hero on the town's entrance alone (no garrison hero read in a sequence); a timed
  event's box adding its resources as it opens (`Told::Before`).
- A build's visit (M7 T7c1, *provisional*; design §7.59): the visit's boxes and dialogs take the
  mouse's messages, so the show's end runs no hover where the mouse stayed or moved under them
  (`Screen::visit_next`; a move during the show itself still hovers at its end, none recorded);
  the replay's facts after a build keep the bars shown before it (`TownShown::keep_bars`: a build
  moves no hero and no creature).
- The town-only windows drawn (M7 T6a3, *provisional*, not recorded; design §7.39): the
  Blacksmith's Enter (Buy, none while disabled) and Escape (Cancel) pressing at the key, acting
  at its release (`services::smith_key`); a right press on a Transformer's button its Help.txt
  text held, centred (`Transformer::help`); the creature type's dialog modal on the selected
  stack.
- The town events' boxes (M7 T6c3a, *provisional*; design §7.47, `town::events::EventTowns`): the
  town's boat spot not read, so an event's Shipyard is never built; the Grail's building never
  forbidden; a standard set's level-2 dwelling not drawn (the situations' sets are chosen ones).
- The town events' boxes in a single game (M7 T6c3b, *provisional*; design §7.48): at a single
  game's start its first hero, else its first town, selected where none is (as a hot seat's
  cover's; `next_hero_find` not followed); the first box adding no resources when the facts were
  read under it (`Told::Before`, `turn-town-visit`'s adds none).
- The town events' boxes in play (M7 T6c4, *provisional*; design §7.49): `Painter::played_starts`
  laying them out as a recording's, a single game's before its start's redraw with no window or
  facing read (the window the turns before left); play's computers' turns out of sight draw none.
- The hall's popup and its building's dialog's keys (M7 T8, R2-2, *provisional*, not recorded;
  design §7.25, §7.28): a right press on a slot holds its dialog as the still `build-popup`'s
  (no cursor), every input dropped until the release, which shows the hall again with its hover
  at the mouse; Enter presses an enabled Build, Escape Cancel, each acting at its key's release
  (the Blacksmith's pair); the kingdom bar's boxes over the hall not modelled (`MCL-STUB-206`).
- The town screen's closure fixes (M7 T8, *provisional*; design §7.9, §7.16, §7.19): the keys
  dropped while an arrow is held (`h3_ui::input`'s rule; the original's loop not read for keys);
  a switch's mouse moves dropped, their point kept (the load's hover at the mouse; whether the
  original hovers there after the switch's end not recorded); the split mode kept across a
  switch's load as the original's +0x1C4 (written by neither `town_screen_load` nor the switch's
  sites), the model drawing its frames with any stack selected, so a select after a switch or a
  portrait's select in that mode draws them where the original's select draws its place alone
  (`garrison_bar_redraw` with −1, 0x5D4C79; not recorded).
- The panel's picture after a build in play (M7 T8, R3-5, *provisional*, not recorded; design
  §7.22, §7.28): every change's facts after a build (a bar's move, Upgrade, Dismiss, a split, a
  hire's close, the hero screen's close, the Transformer, the spell book, the Blacksmith's box)
  keep the panel's picture and the list as the load drew them (`TownShown::keep_panel`,
  `town_play`'s `facts_after`) until the next load, a switch's (`town_garrison_click`'s end
  redraws the bars alone); no recording has a change after a build.
- An ally's hero visiting the viewer's own town in play (M7 T8, R3-3, *provisional*, not
  recorded; design §7.30, §7.35): the hero on the entrance, any player's, is the visitor (the
  lower bar, its army the view's `HeroInfo::army`, the bar another player's for §7.30's owner
  tests, `TownShown::visitor_ally`), so the spell book's buyer is the engine's (the visitor, else
  the garrison hero); the view tells no details of an ally's hero, so no book is offered to it
  (the original offers it the book: its spell book and the treasury against the price), nor to
  the garrison hero then; its portrait's hero screen does not lay out (play's is the viewer's,
  M6's: told, the window closed at once); the close selects no hero for it.
- The garrison hero's hero screen and quick view in play (M7 T8, R3-1, *provisional*, not
  recorded; design §7.54): M6's `hero::of` and `hero::quick` take an own garrison hero from
  `Adventure::garrison_heroes` (its own army, points and marks; no tile: its town's anchor,
  unused), its kingdom's list the heroes on the map (GAM-HER-003: no garrison hero in it); the
  original's `hero_list_place` gives −1 for it, so `hero_screen_list_slot` moves the frame 138 to
  no row: its row where `hero_screen_create` puts it, not read (ours the first row's, as an ally's
  met hero's). Every caller of `hero::of` lays a garrison hero out so (the Thieves' Guild's own
  best hero too). M6's functions touched (sub-lane `map-client-sub1`): `hero::of`, `hero::quick`,
  the new private `hero::garrisoned`; host test
  `play::tests::town::the_garrison_heros_portrait_opens_its_hero_screen_and_holds_its_quick_view`.
- A specialist's Upgrade (the inbox's E09 T92d read-in, *provisional*; design §7.61): the
  row's hero's details for `h3_towns::upgrade_targets` made from the view's `HeroInfo` (its type,
  level and experience, the rest empty: the specialty reads the type alone); a hero the view does
  not list offered the town's.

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

44. **[LOOK] A click on a wandering monster's own tile** from farther than one tile shows no path and walks
    nowhere; a click beside it walks and fights (since E08; `MCL-STUB-55`). A player meets it in every
    game. *Recommended:* the view adds the last step (the inbox), right after M8.
