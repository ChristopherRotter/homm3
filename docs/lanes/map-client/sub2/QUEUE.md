# Map client sub-lane 2 — QUEUE (E24 M7)

Tasks of `map-client-sub2` in order, then its inbox. The task format, the runner/worker model and
the `in progress` mark: `docs/08-work-process.md`, "Queues and long runs"; the sub-lane:
"Sub-lanes". Every task's cut is confirmed with the user at its start, as the lane's.

## Tasks

### E24 M7 T1a2 — the original's town screen read: the panel

- **Scope:** the panel below the view and the screen's frame: `town_dialog_create` 0x5C34D0's items
  (their places listed at T1a1, design §7.5 and the map entry: the town's picture, name and income,
  the hall's and the fort's icons, the creature panel's eight cells, the two bars with their
  portraits, flags and slots, the town list with its arrows, the split and Exit buttons, the status
  bar) and what draws them (the bars `town_screen_bars` 0x5C6E10, the creature panel
  `town_creature_panel` 0x5C5B40, the town list, the resource bar and the date, their hover texts
  in `town_screen_hover`), the screen's opening and closing, its music and sounds; compared with
  VCMI 1.7.5 as T1a1.
- **Acceptance:** `E24-design-m7.md`'s panel sections; `docs/exe/map.toml`; the situations T1b
  must record for the panel; the log's "M7 T1a2".
- **Depends on:** T1a1 (done 2026-12-04: `E24-log-m7.md`, "M7 T1a1"). **Status:** ready.

### E24 M7 T1b — the original's town screen recorded

- **Scope:** the harness's town screen situations and sequences (an additive change of the common
  harness: a situation's town with its buildings and heroes written through `h3_map::writer`, the
  town screen opened as E09's reads open it, `h3adv`'s `town_screen`), recorded under Wine: a town
  per faction with every building and with few, the bars with a visitor and a garrison hero, the
  animations over time, the hover over a building, a right-click; nothing drawn by the client yet.
- **Acceptance:** the recordings T1a listed, kept as the lane keeps its situations and timelines;
  the log's "M7 T1b".
- **Depends on:** T1a1, T1a2. **Status:** waiting; cut with the user at its start.

### E24 M7 T2 to T8 (outline; each written in full and cut with the user at its start)

- **T2** the town screen drawn and animated as recorded (every still and timeline of T1b exact:
  the view, the buildings, the panel, the outlines and status texts, the descriptions).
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
