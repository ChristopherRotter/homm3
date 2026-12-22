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
- **T6c** (the map Tavern) and **T6d** (the market): their cuts and pieces in full in
  `QUEUE-ARCHIVE.md` ("Tasks (moved at M6 T6e, 2026-12-22)").
- **From T6e on in parallel** (the user's instruction of 2026-12-21): one builder and one branch a
  task, each with its own ids (the HANDOFF), an integrator merging them one after another. **T6e**
  the Hill Fort (`map-client/e24-m6-t6e`); **T6f** the Altar of Sacrifice with its level-ups
  (`map-client/e24-m6-t6f`). Two tasks added:
  - **T6g** (`map-client/e24-m6-t6g`, **done** 2026-12-22: design §6.46, §6.47, the log's "M6 T6g")
    the view of the world: View Earth and View Air cast from play's book
    (`AdventureEvent::WorldViewed`, protocol v147), the original's screen read, drawn, recorded and
    played in place of `Notice::World`; `MCL-STUB-109` lifted, `-120` and `-121` new.
  - **T6h** (`map-client/e24-m6-t6h`) the combination's question after a gain (a purchase, a
    pickup, a reward: `MCL-STUB-111`) and the right presses over the army dialog's creature dialog
    (`MCL-STUB-101`).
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
  **T6d done**; **T6e done** 2026-12-22 (the Hill Fort; design §6.41, the log's "M6 T6e"; MCL-Q229
  to MCL-Q231 answered (b)); **T6g done** 2026-12-22 (the view of the world; MCL-Q245 to MCL-Q248
  answered as built, MCL-Q249 (b) queued below); **T6f done** 2026-12-22 (the Altar; design §6.43
  to §6.45, the log's "M6 T6f"; MCL-Q235 to MCL-Q239 answered and built; `MCL-STUB-115` new);
  **T6h in progress** on its branch.

### The profiles' next pass — MCL-Q249 (b)

- **Scope:** under `strict-fixed` (without `ADV-QUIRK-88`) the view of the world shows an explored
  tile's object and the hero over it both, as it does an unexplored one's: the window is given the
  game's profile (`GameManifest::profile`'s quirks) and play's own sights keep the object's symbol
  under the hero's. Where: `h3_map_view::world` (`world::told` and the sights of the viewer's own
  view), `crate::world_play` (`Hosted::open`); design-m6 §6.47.
- **Acceptance:** tested in both profiles; `faithful` unchanged (`h3map.py world --drawn` the same).
- **Depends on:** T6g. **Status:** waiting for the lane's next pass over the profiles (the user,
  2026-12-22).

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
- **Depends on:** T7. **Status:** the reviewers' findings on what is merged being fixed ahead, in
  parallel (the user, 2026-12-21): `map-client/e24-m6-t8-host` (the dialogs' host; closes M8's
  R4-4, the inbox's 2026-12-22 entry), `map-client/e24-m6-t8-map` (the map); the rest waits on T7.

## Inbox

Moved verbatim from the lane's inbox at T0 (2026-12-04).

- 2026-12-22 (this lane, E24 M8 T9 fm2, **#1770**; **for `map-client-sub1`, with M6's closure**): the
  review's R4-4 (what is open as the viewer's own time runs out) is not fixed on M8's side: your
  `f8b1e8bba` (`map-client/e24-m6-t8-host`) fixes it whole (`dialogs::Attended`), the town screen, the
  hero screen and the host's dialogs too; it closes M8's finding when it merges. A trial merge of
  that branch with B conflicts in five files: `play.rs` (keep both mod lines), `play/tests/town.rs`
  (`with_drawn` as the base, `with_game` on it), `town_play.rs`'s `tick` (yours, with its tavern pass
  and fm2's `list_moved` check kept), `h3-map-view`'s `timeline/tests.rs` and `docs/stubs.toml`.
  *(Taken verbatim from the lane's inbox at T6e, 2026-12-22.)*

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
