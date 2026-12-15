# Map client sub-lane 2 — QUEUE (E24 M7)

Tasks of `map-client-sub2` in order, then its inbox. The task format, the runner/worker model and
the `in progress` mark: `docs/08-work-process.md`, "Queues and long runs"; the sub-lane:
"Sub-lanes". Every task's cut is confirmed with the user at its start, as the lane's.

## Tasks

T1 to T6 done (the log's "M7 T1a1" to "M7 T6d4"; design §7.1 to §7.55; T5's and T6's entries
in `QUEUE-ARCHIVE.md`).

### E24 M7 T7 — a whole hot-seat game through the town screen (cut at its start 2026-12-15)

- **Scope:** a whole two-human hot-seat game whose turns go through the town screen: both towns
  opened, built in every day, their dwellings' and the fort's hires, the spell book's and a war
  machine's purchases, the Transformer's work, an Upgrade, the bars' moves and a split, the
  heroes' moves, a switch, the town events' boxes, a Den of Thieves' guild, a battle's level-up
  and the new week's growth; every command the engine's (`h3_map_client::script` through the hot
  seat's session, M5 T7a's), then the same game in the window opening each window (M5 T7b's).
  The market, the Tavern, the Shipyard and the University keep their notice until M6's T6
  merges them (the user, 2026-12-09): their clicks show it (no command). The Castle Gate's
  arrival, once hosted (`MCL-STUB-7`), is a load of the town screen: it asks
  `GameQuery::TownScreen` as the opening and a switch do (design §7.56); not in T7.
- **The cut** (the user, 2026-12-15; the four offered recommendations taken):
  - **T7a** (**done** 2026-12-15: the log's "M7 T7a", design §7.57) the game headless by a
    script: the new two-human situation `map/town/situations/game-play.toml` (Red's Castle
    Ravensford and Thornwick, Blue's Necropolis Gloomhallow with its Transformer, a Den of
    Thieves, a town event each, a neutral stack), its script `clients/map/games/town-game.txt`
    to **day 8** (the user: a week of builds and the new week's growth and hires; 98 commands
    accepted, 0 refused, 1 battle); the replay verified, both records read, each seat's view the
    engine's after every line; `script::tests` pins its report and the final hash
    (0xdbe31e594afbc0f8 at T7a; 0x4cca9feb9f311c8d since E12 T28b's state hash v36).
  - **T7b** (kept whole by the user at its start, 2026-12-15; rejected: by days 1–4 and 5–8, by
    player's turns; **done** 2026-12-15: the log's "M7 T7b", design §7.58) the same game in the
    window by hand (`town-game.window.txt` under Xvfb by
    `h3play.py`): each window opened from play, every frame read back exact, the window's replay
    the script's byte for byte, both records the same; the script re-made where the window
    cannot play a line (M5 T7b's way).
  - **T7c, a build's visit** (`MCL-STUB-205`, design §7.55) its own task after T7b (the user): the
    game builds the Stables and the buildings visited once only with no hero in their town
    meanwhile; its line added to the game when the stub is lifted. **Cut by the user at its
    start** (2026-12-15 evening; the recommended of four): **T7c1** (**done** 2026-12-15: the
    log's "M7 T7c1", design §7.59; `Screen::build_visit`, the sequences' `build_visit`) the
    original's builds with a visit recorded (a Dungeon's Academy of
    Battle Scholars built with a garrison hero and a visitor: their boxes and level-ups; a
    Castle's Stables built with a visitor) and the model's build show running the visit's steps
    before its dissolve, the replay host's, drawn exact; **T7c2** play's host (the engine's events
    of `TownCommand::Build`, the level-ups answered over the screen, `MCL-STUB-205` lifted, a play
    game: the model takes the steps by `Screen::build_visit` in the answer to `Ask::Build`) and
    **T7c3** the town game's line (a build with a visit at its end, the script's report
    and hash and the window file re-run), together in a later session.
- **T8** M7's closure: the reviewers, the review list, the kit `m7a`, a hand test.

## Inbox

- 2026-12-15 (the town lane, E09 T92b, `town/e09-t92`, `cross-lane`; MCL-Q309 (b) narrowed,
  answered; **built for you, docs left**): protocol **v143** (no new bump). The guild's
  `GuildHero::hero` is the best hero's id where `hero_looks.heroes` gives it a look of its own,
  else none (any other id would tell a tavern's history, TWN-Q53). `thieves::hero_look` now takes
  `(hero, hero_type)` and shows that hero's own look over its type's (`HeroLooks::of`), else the
  type's look as before; play passes the guild's id, the stills (`thieves_window`) none. Its test
  `a_best_heros_look_by_its_id_else_its_type`. Left for you: design-m7 §7.41/§7.44 (the lines
  "by its type's look (MCL-Q309 (a))") and your HANDOFF's "Open: MCL-Q309"; a hand test with a
  renamed map hero as a column's best when convenient.
- 2026-12-15 (the town lane, E09 T92a, `town/e09-t92`, `cross-lane`; MCL-Q311 (a); **for you
  to build: `MCL-STUB-8` stands**): protocol **v143**. The game's start now tells day 1's start
  whole, in a new message `ServerMessage::GameStartEvents { n, events }`, once, right after the
  viewer's first `GameSnapshot` (and its `GameClock`), before the turns, to each viewer that may see
  any of it (`h3_game::GameState::start_events` projected as a later turn start's `GameEvents`:
  `ResourceGained`/`ResourceLost`, `TimedEventFired` and `TownEventFired` with their texts, each town
  event's `TownBuilt` with its views and visits, the creatures' `TownChanged`), in the order they
  fired, **without `TurnStarted`**. **Told, not folded:** the snapshot already shows what they
  made (folding would count the gains twice and list `events_today` twice); a restore and a
  re-taken seat never get it. The old opening `GameEvents` (each `TownEventFired` alone) is gone.
  The client only counts its number (`hot_seat.rs`' `number`, `tests/engine.rs`' `live_since`) and
  ignores it otherwise. Left for you: read it in play's record (`engine::played`: the opening's
  boxes, e.g. a `fired` entry for the first turn, which `TurnStarted` does not mark) and lay them
  out over the opening's cover (`Painter::play_seat`'s `None` arm, a single game's first day);
  `town::fired::of` needs the view before them, and the snapshot is after them (the creatures'
  counts before = the snapshot's less what the events added). Then lift `MCL-STUB-8`.

- 2026-12-15 (`map-client-sub1`, E24 M6 T5e, `map-client/e24-m6-t5e`; **for the town screen's
  Castle Gate, when you host it; nothing to change now**): the town list dialog of Town Portal
  and the Castle Gate (`town_gate_dialog_create` 0x5C1AB0, `TPGate.pcx`) is built shared:
  `h3_ui::town_gate` (its caller `Caller::TownPortal` or `Caller::CastleGate`, a title, a
  subtitle and the towns), its layout `[town_gate]` in `clients/map/layouts/adventure.toml`
  (read with the recruit dialog's). What the Castle Gate needs (design-m6 §6.28, its last
  point): `Caller::CastleGate` (the `hallinfr.def` frame 22 picture), JKTEXT 40 and 41 as title
  and subtitle (keys of its own to add), its towns the screen player's own Infernos with
  building 22 and no visitor but the screen's (every row takes), Cancel `town_screen_refresh`,
  OK the screen's town changed with the visitor relocated (`town_castle_gate` 0x5D8480); no
  visitor: GENRLTXT 127 (`town_castle_gate_click`).

- 2026-12-11 (the lane, E24 M8 T5b2c3b; taken from the lane's inbox; **for `map-client-sub2`,
  M7's T6d**; T6d's own windows gated and dropped at T6d4, design-m7 §7.54; **the rest stands for
  the windows still a notice**): the town screen opens on another player's turn in a server's view since T5b2c3b (`Screen::wait`, design-m8
  §8.27). A window T6d builds must be gated there as design-m8 §8.25's table reads: the Tavern no
  rumour, Recruit disabled, its hint the offer's name and class; the Shipyard's Build disabled;
  the Castle Gate's OK never enabled; the Marketplace nothing (built: its click does nothing
  then); the Artifact Merchants', the Freelancer's Guild's and the University's changing
  controls disabled (MCL-Q103 (a)). The model knows the turn (its `waiting`, `Screen::wait`), the host
  (`town_play::Fixed::waiting`); no command may be sent then (a server refuses it). Since T5b2c3c
  (design-m8 §8.28) a message the session keeps on such a turn ends the screen with its cancel:
  a window T6d adds over the screen must be dropped there too (`town_play::Hosted::cancel` for
  the host's, the model's `Screen::cancel` for its own).

- 2026-12-10 (`map-client-sub1`, E24 M6 T4b4, `map-client/e24-m6-t4b4`; **for the town screen's
  two heroes' meeting, when you take it; nothing to change now**): the meeting is hosted in play
  (design-m6 §6.20): `crate::meeting_play::Hosted` over the session's `Decision::Meeting`, drawn
  with `hero_play::Fixed` (`no_dismiss` for its portraits' screens). `Session::artifact_held`
  (`Host::artifact_held`) now takes two heroes, `(off, onto)`: the hero the held artifact is off
  and the one dropped on (the hero screen's `(hero, hero)`). A session without the reads leaves
  `meeting::Open::with_artifact_moves` off.

- 2026-12-06 (`map-client-sub1`, E24 M6 T3a, `map-client/e24-m6-t3a`; **for your town
  screen, when you draw a hero's name or portrait**): protocol v114's
  `GameObservation::hero_looks` (`HeroLooks::of(hero, hero_type)`: the map's own name and
  portrait, none the type's) and an own hero's `HeroFacts::primary` (with its artifacts'),
  `morale`, `luck` (its own, unclamped) and `mana_max`: no map text or client table for them in
  play (design-m6 §6.5).
