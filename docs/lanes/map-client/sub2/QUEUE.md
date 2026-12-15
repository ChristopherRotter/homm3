# Map client sub-lane 2 — QUEUE (E24 M7)

Tasks of `map-client-sub2` in order, then its inbox. The task format, the runner/worker model and
the `in progress` mark: `docs/08-work-process.md`, "Queues and long runs"; the sub-lane:
"Sub-lanes". Every task's cut is confirmed with the user at its start, as the lane's.

## Tasks

T1 to T7 done (the log's "M7 T1a1" to "M7 T7c2 and T7c3"; design §7.1 to §7.60; T5's, T6's and
T7's entries in `QUEUE-ARCHIVE.md`).

### E24 M7 T6e and T8 (outline; each written in full and cut with the user at its start)

- **T6e** M6's market, Tavern, Shipyard and University over the town screen, once M6's T6 merges
  them (the user, 2026-12-09; their notices meanwhile, T7 played without them), gated on another
  player's turn as the inbox's 2026-12-11 entry reads; with the Castle Gate (`MCL-STUB-7`, the
  inbox's 2026-12-15 entry) if the user wants it then. Before T8 or after it: the user's call at
  T8's start.
- **T8** M7's closure: the reviewers, the review list, the kit `m7a`, a hand test.

## Inbox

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
