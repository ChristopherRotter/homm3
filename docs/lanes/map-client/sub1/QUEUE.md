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

### E24 M6 T4 — the meeting and a garrison's exchange (cut by the user at its start, 2026-12-09: T4a, T4b)

The meeting of two heroes (GAM-DEC-003) and a map garrison's exchange (GAM-DEC-009, `ArmyRef`'s
map garrison while its exchange is open), on T1's and T3's parts; read, recorded and compared,
both in play in place of their notices. The user's choice at T4's start: the garrison's exchange
first (the army dialog's base), the meeting's screen after.

#### E24 M6 T4a — a map garrison's exchange

**Done** 2026-12-09 (the log's "M6 T4a"; design §6.15: fifteen recordings exact, the exchange
hosted in play as the army dialog, `MCL-STUB-7` narrowed).

#### E24 M6 T4b — the meeting (cut by the user at its start, 2026-12-09: T4b1 to T4b4)

The meeting's exchange screen (`meeting_exchange_screen` 0x4AADF0, `swap_manager_create`
0x5AE500, `swap_manager_proc` 0x5AFDF0, `swap_manager_close` 0x5AED20; survey `E08-army.md` §2.3,
§3.2, §5.2): read, recorded and compared, in play in place of its notice. The user's cut: the
screen as it opens with its status line, then its boxes and moves, then an ally's hero's facts
(the user's `cross-lane` consent given at the cut), then the meeting in play.

##### E24 M6 T4b1 — the screen as it opens, and its status line

**Done** 2026-12-09 (the log's "M6 T4b1"; design §6.16: twenty-six recordings exact,
`h3_map_view::meeting`, `h3-map-view meeting`, `h3map.py meeting`).

##### E24 M6 T4b2 — its boxes and every move (cut by the user at its start, 2026-12-09: T4b2a to T4b2c)

On T4b1's screen, read, recorded and compared (`h3-map-view meeting` playing the engine's
commands in-process, as `hero`). The user's cut: the boxes, then the armies' moves, then the
artifacts' moves with the arrows and OK's close.

###### E24 M6 T4b2a — the boxes of a press and the portraits' hero screens

**Done** 2026-12-09 (the log's "M6 T4b2a"; design §6.17: twenty-nine recordings exact, the hero
screen's boxes shared, a portrait's hero screen hosted, MCL-Q207 and Q208).

###### E24 M6 T4b2b — the armies' moves

- **Scope:** `swap_army_click` 0x5AF2B0 (the left button: a stack of the viewer's hero selected,
  its selection frame; the selected again its creature dialog run modally, its Dismiss while that
  army keeps another stack; Split or Shift with the target empty or of the same creature the
  split dialog with both flags 1; else `swap_army_move` 0x5B0DA0: a merge, a swap within an army,
  a move or swap between the heroes, its refusals (an army's last stack never to an empty slot; a
  team-mate's hero an empty slot only); the selection cleared after every second click), Split's
  button and its mode (`sub_5B10D0`), the status texts with a selection (`swap_screen_hover`'s);
  the heroes' armies after the inputs the original's (the harness's after-state, as `hero`'s).
- **Acceptance:** each move and refusal as recorded; the armies after the inputs the original's.
- **Depends on:** T4b2a (done). **Status:** next; likely cut again at its start.

###### E24 M6 T4b2c — the artifacts' moves, the backpacks' arrows and OK's close

- **Scope:** `swap_worn_click` 0x5AF590 and `swap_backpack_click` 0x5AF990 with the left button
  (the book and the Catapult never traded, GENRLTXT 22 in an OK box; a pick-up from the viewer's
  hero; a drop's swap or insertion on either hero, `backpack_refusal_text`'s refusals; the held
  artifact and its cursor, T3c2's; the lit positions, `swap_worn_refresh`'s frame 144 over the
  layers), a combination's question's yes (the disassembly or assembly, then the screen given
  again), the backpacks' arrows (`sub_5B10D0`), OK's close with the held artifact given back to the
  visitor (`swap_manager_close` 0x5AED20); the heroes' artifacts after the inputs the original's.
- **Acceptance:** each move as recorded; the artifacts after the inputs the original's.
- **Depends on:** T4b2a (done). **Status:** waiting (after T4b2b).

##### E24 M6 T4b3 — an ally's hero's facts in the engine's view

- **Scope:** `HeroInfo::facts` for the visitor's owner while its meeting with an ally's hero is
  open (GAM-TEM-003, as `details` and `army` since E10 T3b1; the user's `cross-lane` consent given
  at T4b's cut, 2026-12-09): the engine's projection (`h3-game`'s `observe`, the adventure lane's)
  and the wire (`h3-protocol`, the server lane's) in a `cross-lane` pull request, noted in both
  lanes' inboxes; `h3_map_view::meeting::of` takes an ally's hero (the right arrow
  `trarrowr.pcx`, its gifts alone); recorded with an allied situation (a third colour of another
  team, TRAPS).
- **Acceptance:** the meeting with an ally's hero drawn as recorded; the engine's bench gate
  before its pull request (TRAPS).
- **Depends on:** T4b1 (done). **Status:** waiting (before T4b4).

##### E24 M6 T4b4 — the meeting in play

- **Scope:** play hosts the meeting's screen in place of its notice (`Notice::Meeting` asked as a
  window, as T4a's exchange), its moves the session's, OK the decision's `Close`; a played game
  file (`clients/map/games/meeting.window.txt`); `MCL-STUB-7` narrowed.
- **Acceptance:** the meeting in play in place of its notice; its window game read back exact.
- **Depends on:** T4b2 (T4b2a to T4b2c), T4b3. **Status:** waiting.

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

- 2026-12-09 (the lane, E24 M8 T3e1, `map-client/e24-m8-t3e1`; **for your screens, nothing to
  change; merge `master` before your next push**): the session tells each seat its own heroes'
  details when they changed (`ServerMessage::GameDetails`, protocol v130, design-m8 §8.15;
  `SRV-STUB-7`, `-8` lifted), so the seat's view (`Session::view`, the hero screen's) holds an
  artifact picked up, bought or won where it landed, a new day's spell points and a level-up's
  offered levels; `Told::Ended` is gone (a seat's view after its battle is its frames' alone,
  the hot seat's tests compare it with the engine's but for the fold's open stubs).

- 2026-12-09 (the lane, E24 M8 T3d, `map-client/e24-m8-t3d`; **for your screens, nothing to
  change; merge `master` before your next push**): the session tells each seat its own heroes'
  armies when they changed (`ServerMessage::GameArmies`, protocol v129, design-m8 §8.14;
  `SRV-STUB-9` lifted), so `Host::army` is gone: `HotSeat::army` and `Session::army` read the seat's
  own view (a hire's purchases, the creatures joined, a battle's survivors). A record's visit's
  battle carries the army its record told (`engine::Battled::army`, `visits::Told::Fight`'s and
  `Guarded`'s `army`).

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
