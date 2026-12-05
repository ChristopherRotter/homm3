# Map client sub-lane 2 — QUEUE (E24 M7)

Tasks of `map-client-sub2` in order, then its inbox. The task format, the runner/worker model and
the `in progress` mark: `docs/08-work-process.md`, "Queues and long runs"; the sub-lane:
"Sub-lanes". Every task's cut is confirmed with the user at its start, as the lane's.

## Tasks

### E24 M7 T2a — the town screen's view drawn at the stills (in progress 2026-12-05)

- **Scope** (T2, the town screen drawn and animated as recorded, cut by the user 2026-12-05: T2a
  the view at the stills, T2b the panel at the stills, T2c the sequences, cut again at its
  start): the town tables (`clients/map/town/base.toml`, `ab.toml`) read beside the map's asset
  tables (`h3_map_view::town`); a town's pieces from its buildings standing and ever built, their
  frames and counters as `town_screen_piece_draw` steps them (design §7.2: the Castle's Shipyard,
  the Mana Vortex's MCL-Q301), checked against each still's kept pieces; the background and the
  pieces drawn at the still's frame step (`h3-map-view town <kept>`); the stills recaptured once
  for their view's digest (`view` in `kept/`: the panel's rows set to 0) and `h3map.py drawn`
  comparing ours over the view.
- **Acceptance:** the 28 stills' views exact (ours' view digest the original's); the pieces as
  the original held them in every still; ours' digests recorded (`town/kept/drawn.txt`); the
  log's "M7 T2a"; design §7.14.
- **Depends on:** T1 (done 2026-12-04). **Status:** in progress.

### E24 M7 T2b — the town screen's panel drawn at the stills

- **Scope:** the panel below the view as the 28 stills show it (design §7.5 to §7.7, §7.12):
  `townscrn.pcx` in the viewer's colours, the town's picture and name, the hall's and the fort's
  icons, the income, the creature panel's cells and growth texts (packed, the eighth cell), the
  garrison's and the visitor's bars (the crest, the heroes' portraits, the stacks and counts), the
  town list (its top, slots, frame and arrows), Split and Exit, the resource bar and the date,
  the status bar empty; the facts from the kept live part's items. The mask goes: every still
  exact whole (ours' digest the kept `digest`).
- **Acceptance:** the 28 stills exact; ours' digests recorded; the log's "M7 T2b".
- **Depends on:** T2a. **Status:** ready.

### E24 M7 T2c — the town screen's sequences drawn as recorded

- **Scope:** the 18 timelines (design §7.13): the opening's fades and frame steps, the busy
  cursor, the hover with its outlines and status texts, the held boxes (the description box, the
  growth box, the quick view, `dwelling_popup_town` read), the left presses (the OK box, the
  arrows' scroll), Split's frames, the switches, Space and the closing; their frames exact. Cut
  again with the user at its start.
- **Acceptance:** each timeline drawn as recorded; the log's "M7 T2c".
- **Depends on:** T2b. **Status:** ready once T2b is done.

### E24 M7 T3 to T8 (outline; each written in full and cut with the user at its start)

- **T3** the town screen in play: the map's three entries with `TownCommand::Open` (its Vortex's
  and learning's boxes), the town list's switch, Exit back to the map, the music and sounds, the
  bars' heroes (`TownCommand::Heroes`); the town's notice gone, `MCL-STUB-7` narrowed to the
  windows not built yet.
- **T4** the hall and its builds (`TownCommand::Build` with `GameQuery::TownOffer`, the static
  facts from the engine's ruleset; the new building shown).
- **T5** the fort's window and the Mage Guild with the book's purchase (`BuySpellBook`); a
  dwelling's hire M6's recruit dialog (its notice until merged).
- **T6** the town-only windows (the Blacksmith and the Ballista Yard, the Skeleton Transformer,
  the description boxes), the Thieves' Guild's window, the town events' boxes, M6's dialogs hosted.
- **T7** a whole hot-seat game through the town screen, headless by script and in the window by
  hand.
- **T8** M7's closure: the reviewers, the review list, the kit `m7a`, a hand test.

## Inbox

- 2026-12-04 (`map-client-sub1`, E24 M6 T1b1 part two, `map-client/e24-m6-t1b1b`; **for your
  town screen's creature dialog**): the map's creature dialog is
  `h3_map_view::creature::open(sources, view, ((hero, slot), modal, (dismiss, upgrade)), (layout,
  place, player, sizes), question, memory)`; a town opens it with `upgrade` `Some(enabled)` (the
  Upgrade on `Box46x32.pcx` at (74, 236), `iViewCr.def`; disabled while the cost exceeds the
  treasury, E09 survey §8.3) at its own place (the town screen's caller's, not the hero screen's
  (119, 20)), and answers [`Answer::Closed`]`(h3_ui::stats::UPGRADE)` with `TownCommand::Upgrade {
  town, army, slot, target }` (protocol v101; the legal listing names each affordable upgrade's
  target). It builds from an own hero's facts today (`HeroInfo::facts`); a garrison's stack
  without a hero needs a builder of its own (the record's numbers alone: no hero passed,
  0x5F3E11). Recorded over the original's hero screen (`h3map.py creature`, the runbook's "The
  creature dialog"): its entries take the hero screen's slot; a town's would take the town
  screen's bars (`h3adv.SCREEN_ITEMS["town"]`).

- 2026-12-04 (`map-client-sub1`, E24 M6 T1a, `map-client/e24-m6-t1a`; **for your town screen**):
  the battle's and the map's message boxes are one (`h3_ui::message`: `layout` now takes
  `(layout, (medium, small), text, style, picture, (player, bugs))`, and `Style::Popup` for a
  right-click's popup) and the creature dialog is `h3_ui::stats` (the battle's, unchanged). Its
  Dismiss and Upgrade come at M6 T1b; its seam for the town's Upgrade (protocol v101) is told
  here then.

- 2026-12-01 (the town lane, E09 T63, `town/e09-t62`, docs only; **for your planning; nothing to
  do now**): from E09 T69 a team's explored tiles can be lost (the Cover of Darkness hides a disc
  of radius 20 on each new day from day 2, decision 247; a new adventure event `TilesHidden`): the
  map's fog must take tiles back. From T70 a town's creature upgrade (`TownCommand::Upgrade`,
  the original's creature dialog with its Upgrade button, also from the Kingdom Overview).

- 2026-11-11 (the town lane, E09 T19c2, branch `town/e09-t19c2`; **for the town screen's
  builds**, when your viewer offers them): construction is in the game (E09 increment 2). The
  owner builds with `GameCommand::Town(TownCommand::Build { town, building })`, one a town a day
  (TWN-BLD-001 to -007; a refusal is a typed `TownCommandError`, the state unchanged). The hall's
  offer for a client is `GameState::town_offer(rules, player, town)`: `TownOffer { possible,
  buildable, payable }` (the hall's never against not now, now, and within the treasury; the
  owner's town only). Each build, the owner's or a town event's, is told as `GameEvent::TownBuilt
  { player, town, building, event }` (`event`: the town event's place in the town's list, `None`
  for the command), then `TownChanged` to each viewer whose view moved (the owner's buildings;
  everyone's day's mark, fort and Capitol; TWN-VEW-004). The town events fire at their owner's
  turn start (`TownEventFired`; day 1's of the first group in
  `GameState::town_events_at_start`). The golden replays `builds-*` on
  `fixtures/maps/e09-builds-36.h3m` play all of it. Nothing to act on before your town screen
  builds.
