# Map client sub-lane 1 — QUEUE (E24 M6)

Tasks of `map-client-sub1` in order, then its inbox. The task format, the runner/worker model and
the `in progress` mark: `docs/08-work-process.md`, "Queues and long runs"; the sub-lane:
"Sub-lanes". Every task's cut is confirmed with the user at its start, as the lane's.

## Tasks

M6 refined with the user at T0 (2026-12-04): its scope, decisions and exit in the epic's M6
section; the log's "M6 T0" (`docs/epics/E24-log-m6.md`). The `cross-lane` consents of T0: the
battle's spell book and creature dialog moved into `h3-ui` (the client lane's), the hero's facts
added to the engine's view (the adventure and server lanes'). Each window replaces its notice
(`MCL-STUB-7`, narrowed in the task that builds it).

### E24 M6 T1 — the army's parts (cut by the user at its start, 2026-12-04: T1a to T1c)

The army's parts the hero screen, the meeting and the town screen share: the creature dialog, the
split dialog, the army dialog's two bars. Cut in three; the message box under the creature dialog
made one in `h3-ui` (the user's choice over extending the map's copy). **T1a done** 2026-12-04
(the log's "M6 T1a": one message box and the creature dialog in `h3-ui`, `h3_ui::message` and
`h3_ui::stats`).

#### E24 M6 T1b — the creature dialog on the map and the split dialog (cut by the user at its start, 2026-12-04: T1b1, T1b2)

The user's choices at T1b's start: two pieces, the creature dialog **with its facts** first (each
stack's numbers with the hero's, its morale and luck with their sources, added to the engine's view
under T0's `cross-lane` consent), then the split dialog; both **recorded over the original's hero
screen with the host masked** (the order kept: play reaches them with T1c's army dialog, then T3's
hero screen); and (17:54) **`cross-lane` into the ai and battle lanes to avoid duplicated
derivations** (the computer's port of a stack's morale and luck shared, not copied). The reading:
design §6.1.

##### E24 M6 T1b1 — the creature dialog on the map with its facts

**Done** 2026-12-04 in two parts (the log's "M6 T1b1, part one" and "part two": the engine's facts
at protocol v108, PR #1416; eight recordings over the original's hero screen exact,
`h3map.py creature`, MCL-Q200). The Upgrade's seam told in `sub2/QUEUE.md`'s inbox.

##### E24 M6 T1b2 — the split dialog

**Done** 2026-12-05 (the log's "M6 T1b2": `h3_ui::split`, `h3_map_view::split`, `h3-map-view split`,
`h3map.py split`; fifteen recordings over the original's hero screen exact).

#### E24 M6 T1c — the army dialog and a mine's Leave Guards (cut by the user at its start, 2026-12-05: T1c1, T1c2)

The army dialog (`army_dialog_with` 0x5D12B0 over `garrison_dialog_create` 0x5CE830's two bars;
GAM-DEC-004: a join's group or a reward's creatures with no room) and a mine's Leave Guards
(ADV-MIN-002). The user's choices at T1c's start: its overlap with M7 T2b checked first (the
garrison bars alone: `map-client-sub2` builds `h3_map_view::garrison`, T1c works around it and
builds on it), then two pieces. The reading: design §6.3.

##### E24 M6 T1c1 — the army dialog drawn and recorded as it opens

**Done** 2026-12-05 (the log's "M6 T1c1": `h3_map_view::army`, `h3-map-view army`, `h3map.py
army`; twenty-five recordings exact; MCL-Q201; TCOMMAND's keys, `cross-lane` by one word in the
client lane's test with the user's consent).

##### E24 M6 T1c2 — the army dialog's moves and the dialog in play

**Done** 2026-12-05, whole (the user's choice; the log's "M6 T1c2": the clicks' modes 1 to 5
and the right press as the engine's commands, the dialog hosted in play in place of its notice,
`crate::army_play`; twenty-two recordings more exact, Leave Guards walked off and on again;
MCL-Q202, MCL-STUB-101).

### E24 M6 T2 — the recruit dialog (cut by the user at its start, 2026-12-05: T2a, T2b)

The recruit dialog for a dwelling's and a Refugee Camp's hire (GAM-DEC-008, `Decision::Hire`,
`HireAnswer`; the dwelling's hire question play asks since M5 T6e1 leads to it), its counts, cost
and maximum, built so that the town screen's recruitment (M7) opens the same dialog with a town's
dwelling; read, recorded and compared. The user's choices at T2's start: two pieces, the seam as
T1c's (drawn and recorded with its controls first, then the purchase and play), and **the War
Machine Factory taken in T2** (its machines through the same dialog and decision). The reading:
design §6.4.

#### E24 M6 T2a — the dialog read, drawn and recorded

**Done** 2026-12-05 (the log's "M6 T2a": `h3_ui::recruit`, `h3_map_view::recruit`,
`h3-map-view recruit`, `h3map.py recruit`; eighteen recordings exact).

#### E24 M6 T2b — the purchase, the dialog in play and the War Machine Factory

**Done** 2026-12-05, whole (the user's choice; the log's "M6 T2b": the purchase and
`creature_type_dialog_create` read, `h3_map_view::recruit::Open`, the hire questions asked and the
dialog hosted in play, `crate::recruit_play`; twenty-one recordings more exact: the War Machine
Factory, a Refugee Camp, an ally's; MCL-Q203; sub2's inbox told).

### E24 M6 T3 — the hero screen (cut by the user at its start, 2026-12-06: T3a, T3b, T3c)

The hero screen (`hero_screen_proc` 0x4DD2D0, `hero_screen_refresh` 0x4E1A50,
`hero_screen_redraw_stats` 0x4E16D0) from the hero list's portrait and a hero clicked on the map.
The user's choices at T3's start: three pieces, the facts **whole** in T3a (over a cut of the
looks from the totals), and the looks as **a public table in the observation** (over a field of
`HeroInfo` with a fold's gap and over an index on the events). The design: §6.5.

#### E24 M6 T3a — the facts in the engine's view

**Done** 2026-12-06 (the log's "M6 T3a": MCL-Q61, Q65, Q66 built at protocol v114, game state
hash v47, map import v33; the adventure replays re-recorded; play reads them, the client's tables
gone).

#### E24 M6 T3b — the screen drawn and recorded as it opens (cut by the user at its start, 2026-12-06: T3b1, T3b2; T3b3 added by the user's answer to MCL-Q204)

The user's choice at T3b's start: the still first (every item as the screen opens), then the
mouse. The reading (`hero_screen_create` 0x4DE710, `hero_screen_refresh` 0x4E1A50 whole): design
§6.6.

##### E24 M6 T3b1 — the screen's still

**Done** 2026-12-06 (the log's "M6 T3b1": nine recordings exact, the situations giving the
Catapult and the experience; MCL-Q204, the engine's heroes lack the Catapult).

##### E24 M6 T3b2 — the screen's mouse (cut by the user at its start, 2026-12-06: T3b2a, T3b2b)

The user's choice at T3b2's start: the status line first, then the boxes.

###### E24 M6 T3b2a — the status line

**Done** 2026-12-06 (the log's "M6 T3b2a": `hero_screen_hover` 0x4DB660 read whole, design §6.7;
`hero::hint` and `hero::Open`, keys `map.hero.hint.*` over HEROSCRN, `cross-lane` by one word in
the client lane's test with the user's consent; thirty-one recordings exact).

###### E24 M6 T3b2b — the boxes (cut by the user at its start, 2026-12-07: T3b2b1, T3b2b2)

The user's choice at T3b2b's start: the hero's own boxes first, then the things' boxes.

###### E24 M6 T3b2b1 — the hero's own boxes

**Done** 2026-12-07 (the log's "M6 T3b2b1": design §6.8; the primary skills', the specialty's, the
experience's, the spell points', morale's and luck's and the secondary skills' boxes, left and
right; `h3map.py hero`'s presses; twenty recordings exact).

###### E24 M6 T3b2b2 — the things' boxes

**Done** 2026-12-07, whole (the user's choice; the log's "M6 T3b2b2": design §6.9; the portrait's
biography, an artifact's description and SoD's combination questions, the Catapult's box, the
buttons' right-press texts, the army's creature dialog held, a listed hero's quick view
(`hero_displayed_army` read whole); thirty recordings exact; MCL-STUB-102; sub2's inbox told).

##### E24 M6 T3b3 — every hero's Catapult in the engine (MCL-Q204 (a); the user, 2026-12-06)

**Done** 2026-12-07, whole (the user's choice; the log's "M6 T3b3": the core's Catapult a war
machine's artifact, "the same way the other war machines are done", every hero record wearing it,
game state hash v48, `cross-lane`; the replays and reports re-recorded; ninety hero recordings
exact without the situations' Catapult, `worn = []`).

#### E24 M6 T3c — the screen's actions and the screen in play (cut by the user at its start, 2026-12-08: T3c1, T3c2)

The user's choice at T3c's start: two pieces, the screen in play with its buttons and the army's
moves first, then the artifacts' moves; `judgement-day.window.txt`'s fix (the inbox) with T3c1.
No engine change: the engine's `Manage` (`Army`, `Formation`, `Tactics`, `Artifact`, `Assemble`,
`Disassemble`, `Dismiss` with protocol v98's `Critical`) is there.

##### E24 M6 T3c1 — the screen in play, its buttons and the army's moves (cut by the user mid-task, 2026-12-08: T3c1a, T3c1b)

The user's cut mid-task (the play's half being code, not recordings): the moves and buttons first,
the screen in play after.

###### E24 M6 T3c1a — the moves and buttons read, drawn and recorded

**Done** 2026-12-08 (the log's "M6 T3c1a": design §6.10; `h3_map_view::hero::Open`'s moves,
buttons and windows; twenty-one recordings exact, the engine's army and flags the original's;
MCL-STUB-103).

###### E24 M6 T3c1b — the screen in play

**Done** 2026-12-08, whole (the user's choice; the log's "M6 T3c1b": design §6.11; the hero screen
hosted from the list's slot and the map, its moves the session's, its dismissal the engine's with
the hero dissolved off the map at the close, the army dialog's portrait; `judgement-day.window.txt`
in step; sub2's and the client lane's inboxes told).

##### E24 M6 T3c2 — the artifacts' moves (cut by the user at its start, 2026-12-08: T3c2a, T3c2b)

The user's choices at T3c2's start: the held artifact first (read, drawn and recorded, the
engine's moves played in `h3-map-view hero`), then the combinations and play; the hero's stats
while one is held **a read of the engine, no state** (over the engine's stats kept and over a
held place in the hero model). The reading: design §6.12.

###### E24 M6 T3c2a — the held artifact read, drawn and recorded

**Done** 2026-12-08 (the log's "M6 T3c2a": `GameState::artifact_off`, `cross-lane`;
`h3_map_view::hero::Held`, `crate::held`; twenty-two recordings exact, `worn-to-backpack-gap` the
original's gap, MCL-Q205; MCL-Q206; MCL-STUB-104, -105).

###### E24 M6 T3c2b — the combinations' questions and the artifacts' moves in play (cut by the user at its start, 2026-12-08: T3c2b1, T3c2b2)

The user's choices at T3c2b's start: two pieces, the combinations' questions first (in
`h3-map-view hero`), then the artifacts' moves in play; the original's once-per-player memory of
a combination's question (the player record's bits +0xE8) **the client's, per session** (over the
engine's player state, `cross-lane`, and over a question at every completing drop): lost when a
game is reloaded.

###### E24 M6 T3c2b1 — the combinations' questions

**Done** 2026-12-08 (the log's "M6 T3c2b1": design §6.13; the right press's yes the engine's
`Assemble`/`Disassemble`, a drop's question once per player and combination, the move at its
answer; `hero::Open::with_combinations`; twelve recordings exact; `judgement-day.window.txt` run
again).

###### E24 M6 T3c2b2 — the artifacts' moves in play

**Done** 2026-12-08, whole (the user's choice; the log's "M6 T3c2b2": design §6.14; the held
artifact's reads the `Host` seam's G read, `MCL-STUB-106`; the moves in play with the give-back
at the close and the memory per player in the hot seat's seat, `MCL-STUB-105` lifted; the artifact
cursor (type 4) drawn, twelve held recordings exact with it; `hero-artifacts.window.txt` run).
**T3 done.**

### E24 M6 T4 — the meeting and a garrison's exchange

- **Scope:** the meeting of two heroes (GAM-DEC-003; `meeting_exchange_screen` 0x4AADF0: both
  armies and artifacts, HER-ART-005) and a map garrison's exchange (GAM-DEC-009, `ArmyRef`'s map
  garrison while its exchange is open), on T1's and T3's parts; read, recorded and compared.
- **Acceptance:** both in play in place of their notices; their recordings exact.
- **Depends on:** T3 (done). **Status:** next.

### E24 M6 T5 — the spell book and the casts on the map

- **Scope:** the spell book moved from `h3_view::book` into `h3-ui` (`cross-lane` with the client
  lane, consented at T0; the battle's use and captures unchanged) with its adventure spells and
  the map's boxes; the casts (`GameCommand::Cast`, GAM-SPL-001; the inbox's E08 T142a, T143a and
  T143b notes: Fly, Water Walk, Summon and Scuttle Boat, Dimension Door, their cursors under
  `faithful`, `CastFailed`'s boxes, `DaySpellsChanged`) and the other adventure spells as the
  engine casts them; read, recorded and compared. A spell that shows the world (View Air, View
  Earth) draws the world view the unplaced adventure option shares (T0: that option unplaced).
- **Acceptance:** the book and every adventure spell the engine casts played through it; their
  recordings exact.
- **Depends on:** T3. **Status:** waiting.

### E24 M6 T6 — the other visit windows

- **Scope:** a Shipyard's boat (ADV-SHY-002, `AdventureCommand::BuildBoat`), a market
  (GAM-DEC-011; the inbox's E09 T58b note: a town's artifact sales), an Altar of Sacrifice with
  its level-ups drawn over it (GAM-DEC-012; the inbox's E08 T134a note), a Hill Fort
  (GAM-DEC-013, `hill_fort_dialog_proc` 0x4E8850), a University (GAM-DEC-006; the inbox's E09
  T59b1 note: a town's Magic University opens it too), a map Tavern (GAM-DEC-010,
  `map_tavern_hire` 0x4D7890); each built so that the town screen hosts the one it shares (the
  market, the Shipyard, the University, the Tavern: the parallel plan); read, recorded and
  compared. Likely cut at its start.
- **Acceptance:** each in play in place of its notice (`MCL-STUB-7` lifted when none is left of
  M6's); their recordings exact; each shared one's entry told in `sub2/QUEUE.md`'s inbox.
- **Depends on:** T1, T2. **Status:** waiting.

### E24 M6 T7 — a whole game

- **Scope:** a hot-seat game that opens each of M6's windows through play, headless by a script
  and in the window by hand (as M5 T7: `h3_map_client::script`, `play --by-hand`), every command
  the engine's.
- **Acceptance:** the exit's game (the epic's M6 section).
- **Depends on:** T1 to T6. **Status:** waiting.

### E24 M6 T8 — M6's closure

- **Scope:** fresh reviewers (one per area), their findings fixed or asked, M6's review list for
  the user, the kit `m6a` and its notes in the user's `clients/out/win/`, the hand test's findings
  cut with the user, M6 archived (`E24-archive.md`), the README's E24 row (a `shared/` pull
  request).
- **Acceptance:** the exit; the user's checkpoint.
- **Depends on:** T7. **Status:** waiting.

## Inbox

- 2026-12-09 (the lane, E24 M8 T3d, `map-client/e24-m8-t3d`; **for your screens, nothing to
  change; merge `master` before your next push**): the session tells each seat its own heroes'
  armies when they changed (`ServerMessage::GameArmies`, protocol v128, design-m8 §8.14;
  `SRV-STUB-9` lifted), so `Host::army` is gone: `HotSeat::army` and `Session::army` read the seat's
  own view (a hire's purchases, the creatures joined, a battle's survivors). A record's visit's
  battle carries the army its record told (`engine::Battled::army`, `visits::Told::Fight`'s and
  `Guarded`'s `army`).

- 2026-12-08 (the lane, E24 M8 T3b, `map-client/e24-m8-t3b`; **for your screens, nothing to
  change; merge `master` before your next push**): protocol v126 tells the map's texts
  (`OfferKind::OpenBox { text }`, `Fight { text, guards }`, the events' `text`; design-m8 §8.12):
  `window::Session::bodies` and `paint::Bodies` are gone, `Session::sod` tells the hero screen's
  edition (`sod_map`), `Ask::OpenBox` carries its own text; `paint::for_live` and `live_walks`
  take no map bodies (`MCL-STUB-28` lifted).
- 2026-12-08 (the lane, E24 M8 T3a, `map-client/e24-m8-t3a`; **for your screens, nothing to
  change; merge `master` before your next push**): the session tells each seat its open decision
  whole (`ServerMessage::GameDecision`, protocol v123, design-m8 §8.11; `SRV-STUB-5` lifted), so
  `Host::decision` is gone: `HotSeat::decision` and `Session::decision` read the seat's own view,
  and `Session::view` shows a hire, a market, a University, an Altar or a Hill Fort open with its
  view (`recruit_play::hire_view` is the view). `Host::facts` and `Host::army` stay until T3c
  and T3d.
Moved verbatim from the lane's inbox at T0 (2026-12-04).

- 2026-12-06 (the lane, E24 M8 T1b, `map-client/e24-m8-t1b`; **for your screens, nothing to
  change; merge `master` before your next push**): the hot seat's host moved out of
  `hot_seat.rs` into `h3_map_client::host` (design-m8 §8.2, "The seam as built"): the trait
  `Host` (a seat's command or query in, decoded frames out; the reads the wire lacks named with
  their stubs: `decision` SRV-STUB-5, `facts` MCL-STUB-100, `auto` MCL-Q98) and the in-process
  `Local`. `HotSeat`'s methods are as before (`decision`, `facts`, `query`, `play`, `seat`,
  `turn`, …); `hot_seat::{clock, TURN_MINUTES, UNLIMITED}` re-exported. `turn`, `held` and
  `held_over` now read the seats' views, the battle held its frames. A screen that needs another
  read of the engine adds it to `Host` (W, or G with its stub) and `HotSeat`, never a read of the
  session's state in `hot_seat.rs`.

- 2026-12-03 (the town lane, E09 T70, `town/e09-t70`, `cross-lane` with the user's consent, E09
  decision 267; **for your town screen, when you draw the creature dialog; nothing changed in
  your crates**): protocol v101: `TownCommand::Upgrade { town, army, slot, target }` (the
  original's creature dialog's Upgrade from the town screen or the Kingdom Overview: the whole
  stack into the town's upgrade, for the cost difference times the count; `TownReject::NoUpgrade`,
  `CannotPay`); the legal listing names each affordable one with its target.

- 2026-12-03 (the adventure lane, E10 T10b2, `adventure/e10-t10b2`, `cross-lane` with the
  user's consent; **for your hero screen, when you draw the dismissal**): **protocol v98**:
  `wire::game::ManageReject::Critical {}`, the dismissal refused for the hero the scenario's loss
  names (the original's hero screen disables its Dismiss button then, `hero_screen_refresh`
  0x4E1A8E); the legal listing leaves it out. Six more goal maps (`fixtures/maps/e10-goal-hero-36`,
  `-capture-36`, `-monster-36`, `-transport-36`, `e10-loss-town-36`, `-hero-36`) end on day 1 if a
  hand test wants them.

- 2026-11-28 (the town lane, E09 T59b1, `town/e09-t59b1`, `cross-lane` with the user's consent;
  **in your paths, two test literals; for your review**): protocol **v88**'s `UniversityVisit`
  names its place (`place: UniversitySeen`, `Object { object: ObjectRef }` or `Town { town }`) in
  place of `object_type` and `anchor`, as does `GameEvent::UniversityOpened`: a town's Magic
  University (TWN-UNI-001) opens the same decision. Your `h3-map-client` `window.rs` test literal
  and `h3-map-view` `notice/tests.rs`' (now a town's University) follow so that the workspace
  builds; the notice of a University is unchanged.

- 2026-11-27 (the town lane, E09 T58b, `town/e09-t58b`, `cross-lane`; **in your paths, one line;
  for your review**): protocol **v86** adds `MarketWindow::artifact_sales` (a town's artifact sale:
  each place of the hero's that sells, its artifact and price per resource), `MarketScreen::SellArtifact`,
  `MarketAnswer::SellArtifact { place, take }`, `MarketReject::Place` and `NotTradable`; your
  `h3-map-view` `notice/tests.rs`' window literal gained `artifact_sales: Vec::new()` so that the
  workspace builds. The notice of a market window is unchanged.

- 2026-11-25 (the adventure lane, E08 T143b; **for your planning, nothing blocks**): protocol
  v84 casts Dimension Door. Its arrival is `AdventureEvent::HeroTeleported` (a teleporter's: each
  end `None` where the viewer does not see it; a hero in a boat takes the boat), after the
  owner's `SpellCast`; a wrong target is the owner's `CastFailed { reason: Target }` (GENRLTXT 71,
  the hero stays, its points and the cast spent). Refusals: `SpellReject::NoPoints` (126),
  `NoCastsLeft` (339), `OutOfWindow` and `NotFree` (no cursor), `WrongKind` (an explored water or
  land target of the wrong kind under `strict-fixed`: no cursor there; under `faithful`,
  `ADV-QUIRK-55`, the original's cursor and 71). The door's cursor: under `faithful`
  (`ADV-QUIRK-51`) the original's on any free tile of the 19 × 17 window, hidden ones too; under
  `strict-fixed` on a seen free tile of the hero's kind or any hidden tile, the hidden target
  revealed alone when it fails. `SpellReject::NotBuilt` is gone. `legal_commands` lists no cast
  until T144a.

- 2026-11-25 (the adventure lane, E08 T143a; **for your planning, nothing blocks**): protocol
  v83 casts Summon Boat and Scuttle Boat. A cast's `SpellCast` now comes before its effect's
  events; a charged failure follows it as the owner's `GameEvent::CastFailed { hero, spell,
  reason }` (`Chance`: GENRLTXT 337 Summon Boat, 338 Scuttle Boat; `NoBoat`: 336; `Target`: a
  hidden target revealed empty under `strict-fixed`). The boats: `AdventureEvent::BoatSummoned
  { boat, from, to, facing }` (the original's dissolve at each end the viewer sees; an end it
  does not see is `None`, as a jump's), `BoatCreated { tile, boat_type }` (facing 2, as
  `BoatBuilt`), `BoatScuttled { tile, boat }`; refusals `SpellReject::NoWater` (335),
  `OutOfWindow`, `NoBoat` (no cursor; 334 aboard is `InBoat`, as Fly's 193). Scuttle Boat's
  cursor: under `faithful` (`ADV-QUIRK-52`) the original's, on any empty boat of the 19 × 17
  window, hidden ones too; under `strict-fixed` on a seen empty boat or any hidden tile of the
  window, the hidden target revealed alone at the cast. `legal_commands` lists no cast until T144a.

- 2026-11-24 (the adventure lane, E08 T142a; **for your planning, nothing blocks**): protocol
  v82 carries the cast on the map: `GameCommand::Cast { hero, spell, target }`, the owner's
  `GameEvent::SpellCast { hero, spell, mastery, cost }` and `AdventureEvent::DaySpellsChanged
  { hero, spells }` (Fly's and Water Walk's levels, the day's Dimension Doors), and
  `OwnMapHero::spells`; the refusals `GameReject::Cast` mirror the original's boxes (GENRLTXT 207
  the points, 748 Cursed Ground, 685 an anti-magic garrison, 193 Fly aboard; a re-cast is the
  original's silent nothing). Fly and Water Walk only so far (T143 the boats and the door), and
  `legal_commands` lists no cast until T144a.

- 2026-11-20 (the adventure lane, E08 T134a, `adventure/e08-t134a`, `cross-lane`; **built, for
  your view's fold; nothing to do now**): the Altar of Sacrifice is entered and its visit sets the
  team's kind mark (k 28: `KindKnown`), then opens `DecisionView::Altar` (`AltarView`: the screens,
  the places, each artifact's and stack's experience, the experience to the next level) with
  `GameEvent::AltarOpened`; a sacrifice tells `HeroChanged` (each removal, then the experience) or
  `StackChanged`, and when its levels open a level-up `DecisionClosed`, `LevelUpOpened`, then
  after the level-ups `AltarOpened` again (decision 371, your note of 2026-11-18 below).
  `h3-map`'s `tests/view.rs` folds `Open::Altar` beside `Open::Market`.
