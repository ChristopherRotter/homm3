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

### E24 M6 T5 — the spell book and the casts on the map (cut at its start 2026-12-10)

- **Scope:** the spell book moved from `h3_view::book` into `h3-ui` (`cross-lane` with the client
  lane, consented at T0; the battle's use and captures unchanged) with its adventure spells and
  the map's boxes; the casts (`GameCommand::Cast`, GAM-SPL-001; the inbox's E08 T142a, T143a and
  T143b notes: Fly, Water Walk, Summon and Scuttle Boat, Dimension Door, their cursors under
  `faithful`, `CastFailed`'s boxes, `DaySpellsChanged`; E09 T78's Town Portal) as the engine
  casts them; read, recorded and compared. **The information spells** (Visions, Disguise, View
  Earth, View Air: the user at the cut) are left to E12's increment 3, which binds them
  (`ADV-STUB-19`): the book lists them, their click in play a notice under a stub (T5f); the
  world view built when E12 binds them.
- **The cut** (the user, 2026-12-10, the six offered; each may be cut again at its start):
  - **T5a** the book moved into `h3-ui` (`h3_ui::book`, `BookLayout::checked`; the battle's
    draws its own free functions): **done** 2026-12-10 (the log's "M6 T5a").
  - **T5b** the book's facts in the engine's view: **done** 2026-12-10 (the user's choice: a
    query asked as the book opens, `GameQuery::Book`, protocol v135;
    `h3_game::GameState::book_spells`, GAM-SPL-002; the log's "M6 T5b").
  - **T5c** the book on the map, cut in two by the user at its start (2026-12-10; three
    offered; design §6.21):
    - **T5c1** (**done** 2026-12-10, the log's "M6 T5c1") the book drawn as it opens from the
      cast button (kind 1) and the hero screen's Spell Book (kind 2), with the remembered
      bookmark, tab and page by kind; its turns, hover lines and keys (the map's table); its
      boxes (GENRLTXT 207's; a spell's whole text with its picture in an OK box) and the right
      button's held boxes (a place's text and picture; the others' `Help.txt`), recorded and
      compared; a damage spell's damage the engine's (the user's choice: `BookSpell::damage`,
      protocol v138, `cross-lane` into `h3-battle`, `h3-game`, `h3-protocol`; GAM-SPL-002).
    - **T5c2** (**done** 2026-12-10, taken whole by the user, the log's "M6 T5c2") the book in
      play through the `Host` seam's `GameQuery::Book`: the cast button and C, the hero screen's
      Spell Book (`MCL-STUB-104` lifted); a cast closed and reported (`MCL-STUB-107`), one memory
      per session (the battles' link `MCL-STUB-108`). **T5c done.**
  - **T5d** (**done** 2026-12-15) the casts without a target recorded, cut in two by the user
    at its start (2026-12-11; three offered; design §6.23):
    - **T5d1** (**done** 2026-12-11: the log's "M6 T5d1", design §6.23) every case that shows
      only the book's close and a box: Fly and Water Walk (their
      casts, the boat's GENRLTXT 193 and Water Walk's charged cast afloat, the silent nothing of
      a level on or Angel Wings and Boots of Levitation worn), Summon Boat's chance and refusals
      on M4 T2d3's timeline (GENRLTXT 334, 335, 336 free, 337 charged), the ground's refusals
      (Cursed Ground's 748 above level 1, an anti-magic garrison's 685); recorded and compared,
      the outcome in the `[[cast]]` table, the engine's refusals and failures mapped to the same
      boxes for T5f. With it the engine's fix (MCL-Q216, the user's: `cross-lane` into
      `h3-game`): Summon Boat's 336 free, after its draw.
    - **T5d2** (**done**) Town Portal below Advanced, cut in two by the user at its start (2026-12-11; two
      offered; design §6.24):
      - **T5d2a** (**done** 2026-12-11: the log's "M6 T5d2a", design §6.24) its four refusals,
        each a free OK box after the book's close (GENRLTXT 126 the movement points, 125 no town
        of the team, 136 in a boat, 124 the nearest town occupied); recorded and compared, the
        engine's refusals mapped to the same boxes for T5f.
      - **T5d2b done** the cast that lands, cut in two by the user at its start (2026-12-14; three
        offered: the landing then the fix, the fix then the landing, whole):
        - **T5d2b1 done** 2026-12-14 (the landing read, design §6.25; built; `cast-portal-lands`
          exact; MCL-Q219 confirmed by a run not kept; the log's "M6 T5d2b1").
        - **T5d2b2 done** 2026-12-15 (taken whole by the user; the engine's fixes MCL-Q218 (a)
          and MCL-Q219 (a), `cross-lane`, the adventure, town and ai lanes' inboxes told;
          `cast-portal-in-town` exact; `cast-portal-guild` not kept, design §6.26; the log's
          "M6 T5d2b2").
  - **T5e done** 2026-12-15 (taken whole by the user; the log's "M6 T5e (part A)" and "(part
    B)"): the casts with a target recorded — Dimension Door's and Scuttle Boat's target dialogs
    and cursors, 732, 71, 339, 126, 338 (eight recordings exact, design §6.27); Town Portal's
    town list from Advanced, `h3_ui::town_gate` shared with the Castle Gate, the caster's own
    town listed (four recordings exact, design §6.28).
  - **T5f** the book and the casts in play through the session (`legal_cast_targets` for the
    targets; `casts::portal_list` for Town Portal's list), the information spells' notice under
    a stub, a window game; the adventure cursor set back at a cast box's close, the original's
    book cursor behind `--bugs original` (MCL-Q217 (b), the user, 2026-12-11); the book's close
    with no cast (Escape: the harness's `[[cast]]` with `spell = -1`, `live` to parse it; the
    close redraws (288, 233) to (743, 292), design §6.26). **With it the engine's change of
    MCL-Q220 (a)** (the user, 2026-12-15; `cross-lane` into the adventure lane's
    `h3-adventure`, its inbox told then): Dimension Door's target on the caster's own tile
    accepted under `faithful` (lands in place, charged as a landing), refused under
    `strict-fixed` (`NotFree` today in every profile).
    **Cut in two by the user at its start** (2026-12-15; four offered: two by target, three,
    the engine's change first, whole):
    - **T5f1** (**in progress**) the casts without a target in play: Fly, Water Walk, Summon
      Boat and Town Portal below Advanced cast through the session (`GameCommand::Cast` with no
      target, the `Host` seam's hot seat and server), the engine's answer turned into the
      loop's cast as a recording's `[[cast]]` table gives it (the cost and mana from
      `SpellCast`, `CastFailed`'s box, the boats' `BoatSummoned` and `BoatCreated`, the
      landing's `HeroTeleported` and reveal) so that the loop draws it as it draws a recording,
      a refusal as `casts::refused`'s box; Visions and Disguise cast (the engine's since E12
      T28b: GENRLTXT 66, the inbox's entry), View Earth and View Air (the engine's refusal until
      E12 T34, `ADV-STUB-19`) play's notice under a stub; MCL-Q217 (b) (the adventure cursor
      set at a cast box's close, the original's behind `--bugs original`); the book's close
      with no cast (Escape: the harness's `[[cast]]` with `spell = -1`, `live` to parse it, its
      drawing, a recording); a window game. `MCL-STUB-107` narrowed to the casts with a target.
    - **T5f2** the casts with a target in play: Dimension Door's and Scuttle Boat's target
      dialogs with the engine's targets for the cursor (`legal_cast_targets`: a `Host` read, the
      wire's asked at its start), Town Portal's town list from Advanced (`casts::portal_list`);
      MCL-Q220 (a)'s engine change (`cross-lane`, above); a window game. `MCL-STUB-107` lifted.
- **Acceptance:** the book and every adventure spell the engine casts played through it; their
  recordings exact.
- **Depends on:** T3 (done). **Status:** in progress (T5a to T5e done; T5f1 in progress).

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

Moved verbatim from the lane's inbox at T0 (2026-12-04).

- 2026-12-15 (the adventure lane, E12 T28b, `adventure/e12-t28b`, `cross-lane` server; taken
  from the lane's inbox at T5f1, its cast part M6's; **T5f1 acts on it**): Visions and Disguise
  are cast on the map since this change (`GameEvent::SpellCast` as every cast; ADV-INF-004): the
  original shows **GENRLTXT 66** to a human at either cast (`adventure_spell` 0x41C490, Visions'
  case 0x41C551, Disguise's likewise; E12's increment 3 design note §42). Protocol v142: the own
  hero view's `DaySpells` holds the two levels (`visions`, `disguise`, the mastery 0 to 3, none
  when off), told after the command as `DaySpellsChanged`. View Earth and View Air stay refused
  until E12 T34 (`ADV-STUB-19`).

- 2026-12-10 (`map-client-sub2`, E24 M7 T6b4, `map-client/e24-m7-t6b4`; **for the tavern dialog,
  when you host it; nothing to change now**): the Thieves' Guild's window is hosted in play
  (design-m7 §7.44): `crate::thieves_play::Hosted::open(s, fixed, &guild)` over the map (the
  `Dialog` of `dialogs::host`; its hover, Exit and right presses its own), opened today from a
  Den of Thieves' box. The tavern dialog's button 11 (`thieves_guild_new` with −1: the viewer's
  tavern count, its towns with a Tavern or Castle's Brotherhood; a map Tavern counts nothing)
  opens the same window with the guild the engine answers `GameQuery::ThievesGuild` with: add a
  `Session` method asked without waiting as `Session::offer` is (`play.rs`'s `hot.ask`,
  `GameAnswer::ThievesGuild { guild }`), the dialog's video paused while it runs
  (`videos_pause`, `videos_resume`). Recorded as stills at levels 1 to 4 from a town's Tavern
  (`h3map.py thieves`, `tavern-1` to `-4`; design-m7 §7.42); level 0, a map Tavern's, waits for
  yours.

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
