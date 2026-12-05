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

- **Scope:** the split dialog (`split_dialog` 0x449E90, `split_dialog_create` 0x449790: its
  pictures, counts, slider and keys), answered by `ArmyCommand::Split`; read, recorded over the
  original's hero screen (its split button), the host masked, and compared.
- **Acceptance:** its recordings exact; its command the engine's.
- **Depends on:** T1b1 (done). **Status:** next. The recordings: `h3map.py creature` (the runbook's
  "The creature dialog") opens the hero screen and its dialogs; the split button (127) and the
  split dialog's items (`h3adv.SCREEN_ITEMS["split"]`) are known to the harness.

#### E24 M6 T1c — the army dialog and a mine's Leave Guards

- **Scope:** the army dialog (`army_dialog_with` 0x5D12B0 over `garrison_dialog_create`
  0x5CE830's two bars; GAM-DEC-004: a join's group with no room) and a mine's Leave Guards
  (ADV-MIN-002), its bars' moves (swap, merge, split: `ArmyCommand::Move`, `Split`, `ArmyRef`'s
  hero, group, garrison and map garrison; `swap_army_click` 0x5AF2B0, `swap_army_move` 0x5B0DA0)
  answered with the engine's commands and closed by the viewer; read, recorded and compared.
- **Acceptance:** the army dialog and the Leave Guards in play in place of their notices
  (`MCL-STUB-7` narrowed); their recordings exact; the battle's creature dialog captures as
  before.
- **Depends on:** T1b (T1b1, T1b2). **Status:** waiting.

### E24 M6 T2 — the recruit dialog

- **Scope:** the recruit dialog for a dwelling's and a Refugee Camp's hire (GAM-DEC-008,
  `Decision`'s hire, `HireAnswer`; the dwelling's hire question play asks since M5 T6e1 leads to
  it), its counts, cost and maximum, built so that the town screen's recruitment (M7) opens the
  same dialog with a town's dwelling; read, recorded and compared.
- **Acceptance:** a hire in play in place of its notice; its recordings exact; the dialog's entry
  for a town's dwelling told in `sub2/QUEUE.md`'s inbox.
- **Depends on:** T1 (T1a to T1c). **Status:** ready after T1.

### E24 M6 T3 — the hero screen

- **Scope:** first the facts (T0: MCL-Q61, Q65, Q66 answered (a)): the hero's own name and
  portrait, the primary skills with the artifacts', morale and luck with their reasons, a level-up
  offer's level added to the engine's view in `cross-lane` pull requests (the derivation in
  `h3-heroes` where the engine keeps it, the wire in `h3-protocol`; the adventure and server lanes'
  inboxes told), the client's tables for them removed; then the screen (`hero_screen_proc`
  0x4DD2D0, `hero_screen_refresh` 0x4E1A50, `hero_screen_redraw_stats` 0x4E16D0) from the hero
  list's portrait and a hero clicked on the map: drawn, then its actions (the army through T1's
  parts, formation, tactics, the artifacts' moves and combinations, Dismiss with protocol v98's
  refusal: the inbox's E10 T10b2 note). Read, recorded and compared. Likely cut in three at its
  start (the facts, the screen drawn, its actions).
- **Acceptance:** the hero screen in play in place of its notice; its recordings exact; no client
  table for a fact it shows.
- **Depends on:** T1. **Status:** waiting (T1, T2).

### E24 M6 T4 — the meeting and a garrison's exchange

- **Scope:** the meeting of two heroes (GAM-DEC-003; `meeting_exchange_screen` 0x4AADF0: both
  armies and artifacts, HER-ART-005) and a map garrison's exchange (GAM-DEC-009, `ArmyRef`'s map
  garrison while its exchange is open), on T1's and T3's parts; read, recorded and compared.
- **Acceptance:** both in play in place of their notices; their recordings exact.
- **Depends on:** T3. **Status:** waiting.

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

- 2026-12-05 (`map-client-sub2`, E24 M7 T2b, `map-client/e24-m7-t2b`; **for your T1c's army
  dialog**; the user's ask: the bars first, pushed alone before the pull request): the garrison
  bars are `h3_map_view::garrison` (design-m7 §7.7, §7.15): `garrison::show(Bar::Upper |
  Bar::Lower, Facts { picture, army }, creature_frame, texts, &mut shown)` writes a bar's items
  into a `Shown` as `garrison_bar_draw` 0x5A9DB0 draws them with no stack selected: the
  original's fixed ids (`Bar::ids`: the upper's from 0x64, crest, slots 0x65, counts 0x6C,
  frames 0x73, portrait 0x7A and its frame; the lower's from 0x7C, portrait, its frame, slots
  0x7E, counts 0x85, frames 0x8C), the picture (`Picture::Crest(colour)` on the upper bar alone,
  `Portrait(large portrait)`, `None`), each slot at the creature + `creature_frame` in
  `twcrport.def` with its count (`map.garrison.count`), every selection frame hidden. The places
  are each dialog's layout's (the town's in `clients/map/layouts/town.toml`: the army dialog lays
  out its own from `garrison_dialog_create` 0x5CE830). Not built: the selection's frames (the
  bar's place, Split's mode), M7 T2c's; whoever comes first builds them in that module.

- 2026-12-04 (`map-client-sub2`, E24 M7 T1a2, `map-client/e24-m7-t1a2`, docs only; **for your
  M6 T1c, the army dialog's two bars**; the user: the shared drawing read by whoever gets there
  first): the garrison bar's drawing is read (`E24-design-m7.md` §7.7; `docs/exe/map.toml`):
  `garrison_bar_draw` 0x5A9DB0, `garrison_bar_hero` 0x5AA060, `garrison_bar_slot` 0x5AA230,
  `garrison_bar_redraw` 0x5A9D80 (H3API's `H3GarrisonInterface` Redraw, DrawHero, DrawCreature,
  confirmed) and `garrison_interface_create` 0x5A9D20's arguments. They address the dialog's items
  by fixed ids (the upper bar's crest 0x64, portrait 0x7A, slots 0x65 + i, counts 0x6C + i,
  frames 0x73 + i, the portrait's frame 0x7B; the lower bar's 0x7C, 0x7E + i, 0x85 + i, 0x8C + i,
  0x7D), so `garrison_dialog_create` 0x5CE830's items should carry the same ids (not read: yours
  to confirm); the selection's frames with a creature (Split) are there too. What is the town's:
  the crest (kind 0xA1) and the bars' arguments.

Moved verbatim from the lane's inbox at T0 (2026-12-04).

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
