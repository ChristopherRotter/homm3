# Map client sub-lane 2 — QUEUE (E24 M7)

Tasks of `map-client-sub2` in order, then its inbox. The task format, the runner/worker model and
the `in progress` mark: `docs/08-work-process.md`, "Queues and long runs"; the sub-lane:
"Sub-lanes". Every task's cut is confirmed with the user at its start, as the lane's.

## Tasks

T1 to T5 done (the log's "M7 T1a1" to "M7 T5d2"; design §7.1 to §7.36; T5's entry in
`QUEUE-ARCHIVE.md`).

### E24 M7 T6 — the town-only windows, the Thieves' Guild, the town events, M6's dialogs (written in full 2026-12-09 at its start) — in progress

T1 to T5 done. The town screen's remaining windows (epic M7, decisions: the static facts from the
engine's ruleset, the dynamic from the view, faithful first), cut by the user at its start into
four parts by window, each read, recorded, drawn and played in the M7 order (each part may be cut
again at its start). Branches `map-client/e24-m7-t6<part>`.

- **T6a** the town-only windows, **taken whole by the user for one session** (stopped at a seam if
  it grows): the Blacksmith's dialog (the Blacksmith 16, a Stronghold's Ballista Yard 22;
  `TownCommand::BuyWarMachine`), the Skeleton Transformer's (a Necropolis's 22;
  `TownCommand::Transform`), the description boxes of the buildings that open nothing (an OK box;
  **the Grail's building 26 added by the user**, E09 T83 having built it). In parts: **T6a1** the
  code read, **done** (design §7.37; the log's "M7 T6a1"); **T6a2** recorded, **done** (design
  §7.38; the log's "M7 T6a2": ten town sequences); **T6a3** drawn, **done** (design §7.39; the log's
  "M7 T6a3": `town::smith`, `town::transformer`, the left click's boxes, the ten sequences exact);
  **T6a4** in play, **done** (taken whole by the user; design §7.40; the log's "M7 T6a4": both
  windows through the session, the holding area as the engine's `Transform`, moves and splits,
  `MCL-STUB-7` narrowed): **T6a done**.
- **T6b** the Thieves' Guild's window (`GameQuery::ThievesGuild`, a Den of Thieves'
  `ThievesGuildSeen`), **written in full 2026-12-10 at its start**: the window (800 × 600: the
  places' flags per row, the players' columns with the best hero's portrait and skills, the
  tactic line, the best creature), its hover's status line, its right presses (a skill's
  description held; the own best hero's screen and the own best creature's dialog held), Exit;
  opened from the map's Den of Thieves (ADVEVENT 142, then the window at the level of 99) and,
  once M6 hosts the Tavern's dialog, from its button (the session's `GameQuery::ThievesGuild`; the
  Tavern's dialog is M6's, so its entry is told in `sub1/QUEUE.md`'s inbox at T6b4). In parts, M7's
  order: **T6b1** the code read, **done** (design §7.41; the log's "M7 T6b1": MCL-Q309, -Q310);
  **T6b2** recorded, **done** (design §7.42; the log's "M7 T6b2": the window's states are stills,
  `h3map.py thieves`: eleven from the Den, with ties, an absent colour, the hovers and the right
  presses, and from a Tavern at levels 1 to 4; level 0, a map Tavern's, waits for M6's);
  **T6b3** drawn, **done** (taken whole by the user; design §7.43; the log's "M7 T6b3": `town::thieves`,
  the flags by the original's sort, MCL-Q309 and -Q310 (a), the held hero screen and creature
  dialog, `h3-map-view thieves`; the eleven stills exact); **T6b4** in play, **done** (taken whole
  by the user; design §7.44; the log's "M7 T6b4": the Den's box and the window hosted over the map,
  `thieves_play`, the right presses held, `town-thieves.window.txt`; the Tavern's way told in
  `sub1/QUEUE.md`'s inbox; `MCL-STUB-7` narrowed): **T6b done**.
- **T6c** the town events' boxes at their owner's turn start, **written in full 2026-12-10 at its
  start**: each fired event's message box (its text and the resources' changes, the map's timed
  events' box), its buildings' boxes (GENRLTXT 587, the hall's pictures, eight a box; the visits'
  boxes of a building just built before them) and its creatures' box (GENRLTXT 588, the
  portraits with their counts), over a hot seat's cover after the map's timed events, at a single
  game's turn start and on the first day (`TownEventFired` with its text since v126, `TownBuilt`
  with its event, the creatures' views). In parts, M7's order: **T6c1** the code read, **done**
  (design §7.45; the log's "M7 T6c1"); **T6c2** recorded, **done** (T6c1 and T6c2 taken for one
  session by the user; design §7.46; the log's "M7 T6c2": `TownSpec::events`, four sequences,
  `drawn = false` until T6c3); **T6c3** drawn, cut at its start in two by its sequences
  (taken whole by the user with a stop at the seam if it grew; stopped there): **T6c3a** the hot
  seat's three, **done** (design §7.47; the log's "M7 T6c3a"); **T6c3b** `turn-town-visit`,
  **done** (taken whole by the user with a stop at its seam, not needed; design §7.48; the log's
  "M7 T6c3b": a single game's start's boxes before its redraw, the visit's boxes of a building
  just built, `MCL-STUB-204` lifted, exact): **T6c3 done**; **T6c4** in play, cut by the agent
  at its start by game (T6c4a a single game's start, T6c4b a hot seat's cover) and taken whole by
  the user, **done** (design §7.49; the log's "M7 T6c4": the boxes from the record's events,
  `town::fired`, `Painter::played_starts`; the lane's `MCL-STUB-8` narrowed to the first day with
  the user's consent, MCL-Q311 (a): the engine lanes asked): **T6c done**.
- **T6d** M6's dialogs hosted from the town screen, those merged: the hero screen from the
  portraits (`no_dismiss`), the hero quick view at (320, 370), the creature dialog's Upgrade
  (`MCL-STUB-202`), a visit's level-ups (`MCL-STUB-201`); the stacks' right presses (the creature
  dialog held with the town) with them. **The market, the Tavern, the Shipyard and the University
  keep their notice** (the user, 2026-12-09): hosted at T7 or a later T6e once M6's T6 merges
  them. **Written in full 2026-12-14 at its start and cut by the user by phase** (T6d1 and T6d2
  taken for one session): **T6d1** the code read, **done** (design §7.50; the log's "M7 T6d1");
  **T6d2** recorded, **done** (design §7.51; the log's "M7 T6d2": `hero-screen`, `hero-right`,
  `castle-upgrade`, `dungeon-levels`, `drawn = false`); **T6d3** drawn (offered cut, taken whole
  by the user), **done** (design §7.52, §7.53; the log's "M7 T6d3": the four sequences and
  `castle-morale` exact, MCL-Q312 settled by recording); **T6d4** in play (next; lifts
  `MCL-STUB-201`, `-202`; the inbox's gating on another player's turn and the cancel at a kept
  message). T6d3 left for it (§7.53's end): play's treasury for the Upgrade's offer and its
  command through the session; the creature's steps in play's creature dialog over the town
  screen; whether an Upgrade or Dismiss disabled on another's turn stays drawn after the close as
  in the replay; the visit's level-ups from the engine's decisions (the replay takes the
  recording's offers, §7.53, provisional).

### E24 M7 T7 and T8 (outline; each written in full and cut with the user at its start)

- **T7** a whole hot-seat game through the town screen, headless by script and in the window by
  hand.
- **T8** M7's closure: the reviewers, the review list, the kit `m7a`, a hand test.

## Inbox

- 2026-12-11 (the town lane, E09 T90a and T90b, `town/e09-t90`, one pull request, `cross-lane`
  with the user's consent; **yours to read in, MCL-Q300, MCL-Q303 and MCL-Q304 built**): protocol
  **v139**: `GameQuery::TownScreen { town }` answered
  `GameAnswer::TownScreen { town, screen: Option<TownScreen> }` (`wire::game::TownScreen { ship,
  growth, share_bp, legion, dwellings }`, the arrays as vectors; `h3_game::town_screen`,
  TWN-VEW-008), for the town's owner and an ally's visiting player, at any time. Ask it at each
  load of the town screen (the opening, a switch, the Castle Gate's arrival) and after each command
  sent from it; draw the ship from `ship`; lift `stub: MCL-Q303` in `town/played.rs` and
  `town/fort.rs` with `growth` (the cells) and the three parts (the growth box: the Statue's line
  (g + the castle's) × `share_bp` ÷ 10 000, the Legion's `legion[level − 1]`, the dwellings'
  `dwellings[index]`, the Grail's the rest). T90b: `TownCommand::Switch { town }` (TWN-GLD-005,
  -006; E09 decision 328): send it for the new town at each switch of the town screen (a list
  slot, Up, Down) in place of nothing; with a visitor there the visitor, then the garrison hero,
  learn the guild's spells (`HeroChanged`), no Vortex, Stables or building visited once; refused
  only as `Open` (`UnknownTown`, `NotOwner`), accepted when it changes nothing. The replay word
  `town switch <town>` (replay format v40). Then move MCL-Q300, MCL-Q303 and MCL-Q304 to your
  answered questions.

- 2026-12-11 (the lane, E24 M8 T5b2c3b; taken from the lane's inbox; **for `map-client-sub2`,
  M7's T6d**): the town screen opens on another player's turn in a server's view since T5b2c3b (`Screen::wait`, design-m8
  §8.27). A window T6d builds must be gated there as design-m8 §8.25's table reads: the Tavern no
  rumour, Recruit disabled, its hint the offer's name and class; the Shipyard's Build disabled;
  the Castle Gate's OK never enabled; the Marketplace nothing (built: its click does nothing
  then); the Artifact Merchants', the Freelancer's Guild's and the University's changing
  controls disabled (MCL-Q103 (a)). The model knows the turn (its `waiting`, `Screen::wait`), the host
  (`town_play::Fixed::waiting`); no command may be sent then (a server refuses it). Since T5b2c3c
  (design-m8 §8.28) a message the session keeps on such a turn ends the screen with its cancel:
  a window T6d adds over the screen must be dropped there too (`town_play::Hosted::cancel` for
  the host's, the model's `Screen::cancel` for its own).

- 2026-12-10 (the town lane, E09 T87, `town/e09-t87`, `cross-lane`; taken from the lane's inbox;
  **MCL-Q308 built; nothing breaks**): the engine closes a town's hire after any purchase
  (`GameState::hire`, GAM-DEC-008 amended; a further answer `NoDecision`, the town's `Recruit`
  reopens it at the lowered count). Your `Close` after a town's purchase
  (`town_frames::windows::answered`, `recruit_play::Recruit::play`) is sent only while the hire
  stays open, so it is never sent now: drop that branch when you next touch them, and move
  MCL-Q308 to your answered questions.

- 2026-12-10 (the town lane, E09 T86, docs only; taken from the lane's inbox; **your questions
  decided, built at E09 T87 and T90**): at `TWN-Q52` (E09 decisions 321, 327, 328; design note
  `E09-design.md` §162, §168). MCL-Q300 and MCL-Q303 by a query, `GameQuery::TownScreen { town }`
  (the ship on the boat spot, the growth's map parts; asked at each load of the town screen and
  after each command sent from it; T90); MCL-Q304 (c), `TownCommand::Switch { town }` (T90);
  MCL-Q308 (b), the engine closes a town's hire after any purchase (T87). Your readers change in
  those pull requests (`cross-lane`); the stand-ins (`stub: MCL-Q303`, the client's `Close` after a
  town's purchase) retire then. MCL-Q302 stays yours.

- 2026-12-10 (`map-client-sub1`, E24 M6 T5c1, `map-client/e24-m6-t5c1`; **for the town screen's
  hero screen, when you host it; nothing to change now**): the hero screen's Spell Book opens the
  spell book over it (design-m6 §6.21, the kind 2): `hero::Open::with_spell_book(memory)` (the
  book's memory the session's: `book_memory()` back at the close), its `Answer::Open(Opening::Book)`
  answered by `Open::open_book(facts, (layout.book, texts), player)` with the facts of
  `h3_map_view::book::facts` over the engine's `book_spells` (`GameQuery::Book` in play, T5c2,
  which lifts `MCL-STUB-104`); the book's boxes come back as the screen's `Opening::Told`, given
  with `Open::give`. The engine's book holds a garrison hero too (GAM-SPL-002).

- 2026-12-10 (`map-client-sub1`, E24 M6 T4b4, `map-client/e24-m6-t4b4`; **for the town screen's
  two heroes' meeting, when you take it; nothing to change now**): the meeting is hosted in play
  (design-m6 §6.20): `crate::meeting_play::Hosted` over the session's `Decision::Meeting`, drawn
  with `hero_play::Fixed` (`no_dismiss` for its portraits' screens). `Session::artifact_held`
  (`Host::artifact_held`) now takes two heroes, `(off, onto)`: the hero the held artifact is off
  and the one dropped on (the hero screen's `(hero, hero)`). A session without the reads leaves
  `meeting::Open::with_artifact_moves` off.

- 2026-12-08 (`map-client-sub1`, E24 M6 T3c2b2, `map-client/e24-m6-t3c2b2`; **for the town
  screen's hero screen, when you host it; nothing to change now**): play's hero screen takes the
  artifacts' moves (design-m6 §6.14): `crate::hero_play::HeroScreen` reads them through the
  session (`window::Session::artifact_moves`, `artifact_held`: `Host::artifact_held`, G,
  `MCL-STUB-106`) and keeps the player's combinations there (`Session::combinations`,
  `remember`); a host of it forwards `Dialog::artifact` (the held artifact as the cursor, type 4,
  `timeline::ARTIFACT_CURSOR`), as `army_play` does. Play takes `--drawn-cursor`
  (`h3play.py run --drawn-cursor`) for a run whose frames read back must hold the cursor.

- 2026-12-08 (`map-client-sub1`, E24 M6 T3c1b, `map-client/e24-m6-t3c1b`; **for your town screen's
  hero portraits, when you take them; nothing changed in your paths**): the hero screen is hosted
  in play (design-m6 §6.11): `crate::hero_play::HeroScreen::open(session, fixed, hero)` lays out
  the viewer's hero's screen from the engine's view, takes the window's inputs
  (`HeroScreen::input` with the session: each move the session's `manage`, the screen from the
  view after it), draws over any frame (`draw`) and tells its close (`closed`, `dismissed`). The
  town screen's portraits open it as the original does with `hero_screen_no_dismiss`
  (`town_garrison_click` 0x5D4EBF, 0x5D4F13: edx 1): `hero_play::Fixed { no_dismiss: true, .. }`,
  as the army dialog's portrait does over its dialog (`crate::army_play`, `take_hero`: the screen's
  inputs until it closes, then the dialog again from the view). The town screen's own refresh after
  it and the map's after its close are yours (the original: `adventure_full_update(0, 0)`, the
  dialog drawn again). Until then its portraits keep `Notice::Hero`.

- 2026-12-07 (`map-client-sub1`, E24 M6 T3b2b2, `map-client/e24-m6-t3b2b2`; **for your town
  screen's heroes, when you draw their right press; nothing changed in your paths**): the hero
  quick view (`hero_displayed_army` 0x52EAD0 at level 2, read whole: design-m6 §6.9) is built:
  `h3_map_view::hero::Quick` (an own hero's: `hero::of`'s `Screen::quick` makes one per listed
  hero from the view, `quick_of`'s reads), `hero::quick_view` (its items' `Shown`, over
  `status::hero_quick_view`: the status window's hero with the army packed, the background in
  the owner's colours) and the layout's `[hero_quick_view]` (`AdventureLayout::hero_quick_view`,
  at the hero screen's (420, 370)). `town_screen_proc` holds the same dialog at **(320, 370)**
  (0x5D40BB and 0x5D4138, its two heroes' portraits): place it there. Also `hero::artifact_box`
  (`artifact_box` 0x4D9A00: an artifact's description at y 28, a scroll's spell's picture), the
  market's and the altar's artifacts' box too.

- 2026-12-06 (`map-client-sub1`, E24 M6 T3a, `map-client/e24-m6-t3a`; **for your town
  screen, when you draw a hero's name or portrait**): protocol v114's
  `GameObservation::hero_looks` (`HeroLooks::of(hero, hero_type)`: the map's own name and
  portrait, none the type's) and an own hero's `HeroFacts::primary` (with its artifacts'),
  `morale`, `luck` (its own, unclamped) and `mana_max`: no map text or client table for them in
  play (design-m6 §6.5).
