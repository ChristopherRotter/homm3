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

### E24 M6 T6 — the other visit windows

- **Scope:** a Shipyard's boat (ADV-SHY-002, `AdventureCommand::BuildBoat`), a market
  (GAM-DEC-011; the inbox's E09 T58b note: a town's artifact sales), an Altar of Sacrifice with
  its level-ups drawn over it (GAM-DEC-012; the inbox's E08 T134a note), a Hill Fort
  (GAM-DEC-013, `hill_fort_dialog_proc` 0x4E8850), a University (GAM-DEC-006; the inbox's E09
  T59b1 note: a town's Magic University opens it too), a map Tavern (GAM-DEC-010,
  `map_tavern_hire` 0x4D7890); each built so that the town screen hosts the one it shares (the
  market, the Shipyard, the University, the Tavern: the parallel plan); read, recorded and
  compared. Likely cut at its start.
- **Cut at its start with the user (2026-12-16), by window, the four the town shares first (M7's
  T6e waits on them):** **T6a** the Shipyard's boat dialog (the map's and the town's:
  `shipyard_dialog_create` 0x5D1EF0, `visit_shipyard` 0x49E2E0, `town_screen_proc` 0x5D3711;
  `OfferKind::Boat` answered by `AdventureCommand::BuildBoat`, the town's `TownCommand::BuildBoat`
  hosted by M7); **T6b** the University (the map's and a Conflux's Magic University:
  `university_dialog` 0x5EF500 with its flag, `DecisionView::University`); **T6c** the map Tavern
  (the tavern dialog 0x5D7EC0 shared with the town's, its Thieves' Guild button at level 0, the
  inbox's 2026-12-10 entry); **T6d** the market (its five screens; cut again at its start);
  **T6e** the Hill Fort; **T6f** the Altar of Sacrifice with its level-ups (cut again at its
  start). Each piece read, drawn in `h3-ui` where the town shares it, recorded exact and put in
  play by one worker agent; each shared one's entry told in `sub2/QUEUE.md`'s inbox as it merges.
  **T6a and T6b taken together** by the user for the session of 2026-12-16 (one branch,
  `map-client/e24-m6-t6ab`, two parts: the Shipyard first).
- **T6c cut at its start with the user (2026-12-17, MCL-Q222):** **T6c1** the tavern dialog read,
  drawn in `h3-ui` (the town's too) and recorded exact, with the week's rumour **modelled in the
  engine first** (the user's choice of three: the dialog draws the rumour it is given with play
  showing none under a stub, the engine's model now, the rumour left out and masked): **T6c1a**
  the engine's rumours (`new_day_week_events`' roll at 0x4C8D48: `rumour_pick_text` 0x4CCF20,
  0x4CCFB0 and 0x4CD170 read, the new game's draw; the rumour and the text rows' used flags in
  the state, told in the player's own view; `TWN-STUB-25` lifted; `cross-lane` adventure and
  server), **T6c1b** the dialog (0x5D7EC0 with `TAVERN.BIK`, the two offers, the selection, the
  hints, Recruit's disabled cases, the right-click hero popup) on that rumour; **the skewed text
  pick fixed in both rulesets** (the user's choice of three: faithful keeps it, fixed in both,
  kept in both): the marked flag's row, no quirk flag; the crash at 256 unused fixed. **T6c2**
  play (the hire through the engine, the Thieves' Guild button at level 0, a window game, sub2
  told). **T6c1a and T6c1b taken together** for the session of 2026-12-17 (one branch,
  `map-client/e24-m6-t6c1`, the engine first). **T6c1 done** 2026-12-17 (design §6.33, §6.34;
  the log's "M6 T6c1a", "M6 T6c1b"; MCL-Q223 answered: the leaders' shifted statistic and the
  Grail's column-only direction fixed in both, the Grail's terrain told).
- **T6c2 (next):** the map Tavern in play in place of its notice: the dialog hosted on
  `Decision::Tavern` (`Recruit(slot)` → `TavernAnswer::Hire`, Cancel → `Close`), the rumour asked
  by `GameQuery::Rumour` as it opens (protocol v149), the clip decoded (`h3_view::clip::Video`,
  frames named by `clip_picture`) and paused around the held hero screen and the guild window,
  the Thieves' Guild button (`Thieves` → `GameQuery::ThievesGuild` at level 0, sub2's window
  hosted over the map), the press samples from `Open::sounds`; **play shows the fixed profile for
  MCL-Q224 and MCL-Q225** (the user, 2026-12-17: each hint shown at once; the second offer's
  portrait drawn after a missing first; the recordings keep `Bugs::Original`); a window game;
  `MCL-STUB-7` narrowed; sub2 told of the hosting. The design: §6.34 ("What T6c2 needs").
  **Cut at its start with the user (2026-12-17, the Thieves' Guild button the seam):**
  **T6c2a** (branch `map-client/e24-m6-t6c2a`, **done** 2026-12-17: design §6.35, the log's
  "M6 T6c2a", `tavern.window.txt` exact) the dialog in play
  on `Decision::Tavern`: the rumour by `GameQuery::Rumour`, the clip running and paused around
  the held view-only hero screen, Recruit → `TavernAnswer::Hire`, Cancel → `Close`, the press
  samples, the fixed profile for MCL-Q224 and MCL-Q225, a window game, `MCL-STUB-7` narrowed,
  sub2 told; **the guild's button a tracked stub** (`MCL-STUB-110`: pressed, nothing opens).
  **T6c2b** (branch `map-client/e24-m6-t6c2b`, **done** 2026-12-17: design §6.36, the log's
  "M6 T6c2b", the level-0 still exact twice, `tavern.window.txt` exact; with the inbox's
  2026-12-16 reading, MCL-Q226 (a): the original's right press with an artifact held kept) the
  guild's button at level 0: a `Session` query for `GameQuery::ThievesGuild`
  asked as `Session::offer` is, sub2's `thieves_play::Hosted` over the dialog with the clip
  paused (`videos_pause`, `videos_resume`), the level-0 still recorded from a map Tavern
  (`h3map.py thieves`, the inbox's 2026-12-10 entry), the window game extended, `MCL-STUB-110`
  lifted.
- **T6d (the market) cut at its start with the user (2026-12-17), by map object** (four offered:
  by map object, by layer (all five screens read, drawn and recorded, then play), screen by
  screen, whole): the window (`market_window_run` 0x5EA130, one dialog a screen, its globals
  E08's `E08-trades.md` §3) built in `h3-ui` so that the town's Marketplace hosts it (M7), each
  piece read, drawn, recorded exact and put in play on `Decision::Market` in place of its notice:
  **T6d1** the Trading Post (kind 1, five Marketplaces, no hero): the window's frame and screens 0
  (resources for resources, `market_resources_create` 0x5DF5F0, `_redraw` 0x5EA6E0, `_proc`
  0x5ECFE0; `MarketAnswer::Trade`) and 1 (the transfer, `market_transfer_create` 0x5E16C0,
  `_redraw` 0x5EAF50, `_proc` 0x5ED550; `MarketAnswer::Transfer` to the window's recipients), the
  buttons between them, Leave; **T6d2** the Freelancer's Guild (kind 3, screen 4, creatures sold,
  `market_sell_creatures_create` 0x5E7C80; `MarketAnswer::Sell`); **T6d3** the Black Market (kind
  2, screen 2, an artifact bought, `market_buy_artifact_create` 0x5E3730; `MarketAnswer::Buy`) in
  play, and screen 3 (an artifact sold, the town's alone through the Artifact Merchants: the
  inbox's E09 T58b note, `MarketAnswer::SellArtifact`) recorded from a town for M7 to host.
  **T6d1 taken alone** for the session of 2026-12-17 (branch `map-client/e24-m6-t6d1`); done
  2026-12-18. **T6d2 taken whole** by the user for the session of 2026-12-20 (three offered:
  whole, read-drawn-recorded first with play after, whole with T6d3's reading; branch
  `map-client/e24-m6-t6d2`); done 2026-12-21. **T6d3 cut by the user at its start (2026-12-21),
  by screen** (three offered: the Black Market now, whole, the Black Market with screen 3's
  reading): **T6d3a** the Black Market (screen 2 read, drawn, recorded exact and in play: the last
  map market off `Notice::Market`), taken for the session of 2026-12-21 (branch
  `map-client/e24-m6-t6d3a`); **T6d3b** screen 3 (a town's artifact sale, never read yet: the
  hero's artifacts and their prices) read, drawn and recorded from a town for M7 to host.
  **T6d3b taken whole by the user (2026-12-21 evening)** (three offered: whole, drawn first with
  the town's recordings next, whole with kind 0's screens 0 and 2 recorded on the way; branch
  `map-client/e24-m6-t6d3b`): screen 3 read to the end (E09 T52's survey §2.4 has most of it:
  `market_sell_artifact_create` 0x5E5730's items, `_redraw` 0x5EBE80, `_slot` 0x5EA5D0, `_proc`
  0x5EDF60, `market_artifact_sale_rate` 0x5ECDC0; its hint and right press new), drawn in
  `h3_ui::market` (`Screen::SellArtifact`, the hero's 18 worn positions and five backpack places
  with the arrows), laid out by `h3_map_view::market` from `MarketWindow::artifact_sales` and the
  hero's artifacts, recorded exact twice from a town (a Marketplace with the Artifact Merchants,
  the harness's market opened from the town screen). **MCL-Q228 answered (a):** SoD's fifth misc
  position is not shown (the original's 18 frames; `TWN-QUIRK-20`'s sale reached after a move in
  the hero screen, as the original). T-20 (`TWN-QUIRK-18`, the price of the place shown) as
  MCL-Q217 (b): the engine's prices in play, the original's labels after a scroll under
  `Bugs::Original` for the comparisons.
- **Acceptance:** each in play in place of its notice (`MCL-STUB-7` lifted when none is left of
  M6's); their recordings exact; each shared one's entry told in `sub2/QUEUE.md`'s inbox.
- **Depends on:** T1, T2 (done). **Status:** **T6a and T6b done** 2026-12-16 (design §6.31,
  §6.32; the log's "M6 T6a", "M6 T6b"; MCL-Q221 answered (a) and built); **T6c1 done**
  2026-12-17 (design §6.33, §6.34); **T6c2 done** 2026-12-17 (T6c2a, T6c2b; design §6.35,
  §6.36): **T6c done**; **T6d1 done** 2026-12-18 (`map-client/e24-m6-t6d1`: the Trading Post;
  design §6.37, the log's "M6 T6d1"); **T6d2 done** 2026-12-21 (`map-client/e24-m6-t6d2`: the
  Freelancer's Guild; design §6.38, the log's "M6 T6d2"); **T6d3a done** 2026-12-21
  (`map-client/e24-m6-t6d3a`: the Black Market's screen 2; design §6.39, the log's "M6 T6d3a";
  MCL-Q227 answered (a), `MCL-STUB-111` the purchase's combination question); **T6d3b done**
  2026-12-21 (`map-client/e24-m6-t6d3b`: the town's screen 3, an artifact sale, read, drawn and
  recorded from a Dungeon for M7; design §6.40, the log's "M6 T6d3b"; MCL-Q228 answered (a)):
  **T6d done**. **Next: T6e** the Hill Fort.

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

Moved verbatim from the lane's inbox at T0 (2026-12-04).

- 2026-12-21 (the adventure lane, E12 T35, `adventure/e12-t35`, `cross-lane` with the user's
  consent (E12 decision 79); **for you when you build the view of the world (`MCL-STUB-109`);
  nothing to change now**): ADV-QUIRK-88 (`quirk.adventure.world_view_hero_hides_object`,
  fix-optional). Under `faithful` (on) a `WorldViewed` view's `sights` hold at most one a tile: a
  hero stands for its tile and hides the object beneath (the original's, D-99). Under
  `strict-fixed` (off) a hero's tile may hold two sights, the object's (a mine, a town) then the
  hero's, in that order (VCMI's object list): a drawing keyed by tile must not assume one sight
  a tile. The wire's shape is unchanged (v147).

- 2026-12-17 (the adventure lane, E12 T34b, `adventure/e12-t34b`, `cross-lane` server; **for
  you to build: the view of the world**): **protocol v147**. View Earth and View Air are cast:
  listed, accepted without a target at their cost, and each tells its caster's owner alone
  `AdventureEvent::WorldViewed { hero, spell: WorldSpell, mastery, view: WorldView }` after its
  `SpellCast` (ADV-INF-010, -011). The view (`wire::game::world`) holds only what the viewer's
  team has not explored: `sights` (a symbol a tile: `SightKind::Pile`, `Mine` with their
  resource, `AbandonedMine` (the original's wood-pile symbol, `ADV-QUIRK-87`), `Artifact`, `Hero`,
  `Town`, each with its owner's colour or none); at Expert View Earth `grounds`/`ground` (each
  unexplored tile's terrain, road and river, packed as the views' tiles) and `flat` (the flat
  objects by type, anchor and masks); and `pictures: WorldPictures` when the session has the
  map's pictures (each shown tile's record whole in `palette`/`tiles`, the decoration standing
  there and the flat objects of the file in `objects` with their `templates`, in the map's
  order), kept by nobody. Nothing lasts: the fold changes nothing. The original's screen
  (`view_world_draw` 0x5FC4C0, E12-log T34a): black, then the explored map as usual and the shown
  ground, then the symbols (`VWsymbol.def`). Lifts `MCL-STUB-109` (play's notice); the minimap
  once after with the mines, heroes and towns (design note §48). Your comments naming
  `ADV-STUB-19` (`cast_play.rs`, `notice.rs`, `casts.rs`) are stale.
  *(Taken verbatim from the lane's inbox at T6d2, 2026-12-21: `MCL-STUB-109` is this
  sub-lane's; not queued yet, to plan after T6.)*

- 2026-12-16 (`map-client-sub2`, E24 M7 T8, `map-client/e24-m7-t8`; **for `map-client-sub1`,
  M6; nothing to change now**): M7's closure fixed the town screen's garrison hero's hero screen
  and quick view in play (R3-1, design-m7 §7.62) by an additive change in M6's
  `h3-map-view/src/hero.rs`: `hero::of` and `hero::quick` now also take an own garrison hero from
  `adventure.garrison_heroes` (a new private `hero::garrisoned`: a `MapHero` with the viewer as
  owner, its army, points and marks, its town's anchor as `pos`), when `kingdom` does not list it;
  every caller of `hero::of`, the Thieves' Guild's too, lays such a hero out. Its list frame sits
  on row 0 (*provisional*, M7's review list: the original's `hero_list_place` gives −1). Mind it
  when you change those functions; test `an_own_garrison_hero_shows_its_screen_and_its_quick_view`
  (`tests/hero.rs`).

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
