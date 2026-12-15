# Map client sub-lane 2 — QUEUE (E24 M7)

Tasks of `map-client-sub2` in order, then its inbox. The task format, the runner/worker model and
the `in progress` mark: `docs/08-work-process.md`, "Queues and long runs"; the sub-lane:
"Sub-lanes". Every task's cut is confirmed with the user at its start, as the lane's.

## Tasks

T1 to T6 done (the log's "M7 T1a1" to "M7 T6d4"; design §7.1 to §7.55; T5's and T6's entries
in `QUEUE-ARCHIVE.md`).

### E24 M7 T7 and T8 (outline; each written in full and cut with the user at its start)

- **T7** a whole hot-seat game through the town screen, headless by script and in the window by
  hand. The market, the Tavern, the Shipyard and the University keep their notice until M6's T6
  merges them (the user, 2026-12-09): hosted at T7 or a later T6e then; a build's visit
  (`MCL-STUB-205`, design §7.55) with them or apart.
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
